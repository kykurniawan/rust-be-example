use anyhow::{Context, Result};
use async_trait::async_trait;
use futures_lite::stream::StreamExt;
use lapin::{
    options::*, types::FieldTable, BasicProperties, Channel, Connection, ConnectionProperties,
    Consumer, Queue,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{error, info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueMessage {
    pub id: String,
    pub payload: serde_json::Value,
    pub retry_count: u32,
    pub max_retries: u32,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl QueueMessage {
    pub fn new(payload: serde_json::Value) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            payload,
            retry_count: 0,
            max_retries: 3,
            created_at: chrono::Utc::now(),
        }
    }

    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    pub fn increment_retry(&mut self) {
        self.retry_count += 1;
    }

    pub fn can_retry(&self) -> bool {
        self.retry_count < self.max_retries
    }
}

#[async_trait]
pub trait MessageHandler: Send + Sync {
    async fn handle(&self, message: QueueMessage) -> Result<()>;
}

#[derive(Debug, Clone)]
pub struct RabbitMQConfig {
    pub url: String,
    pub exchange_name: String,
    pub dead_letter_exchange: String,
    pub prefetch_count: u16,
}

impl Default for RabbitMQConfig {
    fn default() -> Self {
        Self {
            url: "amqp://localhost:5672".to_string(),
            exchange_name: "main_exchange".to_string(),
            dead_letter_exchange: "dlx_exchange".to_string(),
            prefetch_count: 10,
        }
    }
}

pub struct RabbitMQConnection {
    connection: Connection,
    channel: Channel,
    config: RabbitMQConfig,
}

impl RabbitMQConnection {
    pub async fn new(config: RabbitMQConfig) -> Result<Self> {
        let connection = Connection::connect(&config.url, ConnectionProperties::default())
            .await
            .context("Failed to connect to RabbitMQ")?;

        let channel = connection
            .create_channel()
            .await
            .context("Failed to create channel")?;

        channel
            .basic_qos(config.prefetch_count, BasicQosOptions::default())
            .await
            .context("Failed to set QoS")?;

        let instance = Self {
            connection,
            channel,
            config,
        };

        instance.setup_exchanges().await?;
        
        Ok(instance)
    }

    async fn setup_exchanges(&self) -> Result<()> {
        self.channel
            .exchange_declare(
                &self.config.exchange_name,
                lapin::ExchangeKind::Direct,
                ExchangeDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                FieldTable::default(),
            )
            .await
            .context("Failed to declare main exchange")?;

        self.channel
            .exchange_declare(
                &self.config.dead_letter_exchange,
                lapin::ExchangeKind::Direct,
                ExchangeDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                FieldTable::default(),
            )
            .await
            .context("Failed to declare dead letter exchange")?;

        info!("RabbitMQ exchanges setup completed");
        Ok(())
    }

    pub async fn declare_queue(&self, queue_name: &str, routing_key: &str) -> Result<Queue> {
        let mut arguments = FieldTable::default();
        arguments.insert(
            "x-dead-letter-exchange".into(),
            lapin::types::AMQPValue::LongString(self.config.dead_letter_exchange.clone().into()),
        );
        arguments.insert("x-dead-letter-routing-key".into(), 
                        lapin::types::AMQPValue::LongString(format!("{}.dlq", routing_key).into()));

        let queue = self
            .channel
            .queue_declare(
                queue_name,
                QueueDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                arguments,
            )
            .await
            .context("Failed to declare queue")?;

        self.channel
            .queue_bind(
                queue_name,
                &self.config.exchange_name,
                routing_key,
                QueueBindOptions::default(),
                FieldTable::default(),
            )
            .await
            .context("Failed to bind queue")?;

        let dlq_name = format!("{}.dlq", queue_name);
        self.channel
            .queue_declare(
                &dlq_name,
                QueueDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                FieldTable::default(),
            )
            .await
            .context("Failed to declare dead letter queue")?;

        self.channel
            .queue_bind(
                &dlq_name,
                &self.config.dead_letter_exchange,
                &format!("{}.dlq", routing_key),
                QueueBindOptions::default(),
                FieldTable::default(),
            )
            .await
            .context("Failed to bind dead letter queue")?;

        Ok(queue)
    }

    pub fn channel(&self) -> &Channel {
        &self.channel
    }

    pub fn config(&self) -> &RabbitMQConfig {
        &self.config
    }

    pub async fn close(self) -> Result<()> {
        self.connection
            .close(200, "Normal shutdown")
            .await
            .context("Failed to close RabbitMQ connection")?;
        Ok(())
    }
}

pub struct RabbitMQProducer {
    connection: Arc<RabbitMQConnection>,
}

impl RabbitMQProducer {
    pub fn new(connection: Arc<RabbitMQConnection>) -> Self {
        Self { connection }
    }

    pub async fn publish(
        &self,
        routing_key: &str,
        message: QueueMessage,
    ) -> Result<()> {
        let payload = serde_json::to_vec(&message)
            .context("Failed to serialize message")?;

        self.connection
            .channel()
            .basic_publish(
                &self.connection.config().exchange_name,
                routing_key,
                BasicPublishOptions::default(),
                &payload,
                BasicProperties::default()
                    .with_delivery_mode(2) // Persistent
                    .with_message_id(message.id.clone().into())
                    .with_timestamp(message.created_at.timestamp() as u64)
                    .with_content_type("application/json".into()),
            )
            .await
            .context("Failed to publish message")?
            .await
            .context("Failed to confirm message publication")?;

        info!("Published message {} to {}", message.id, routing_key);
        Ok(())
    }

    pub async fn publish_json<T: Serialize>(
        &self,
        routing_key: &str,
        payload: &T,
    ) -> Result<()> {
        let json_payload = serde_json::to_value(payload)
            .context("Failed to serialize payload to JSON")?;
        let message = QueueMessage::new(json_payload);
        self.publish(routing_key, message).await
    }

    pub async fn publish_with_retries<T: Serialize>(
        &self,
        routing_key: &str,
        payload: &T,
        max_retries: u32,
    ) -> Result<()> {
        let json_payload = serde_json::to_value(payload)
            .context("Failed to serialize payload to JSON")?;
        let message = QueueMessage::new(json_payload).with_max_retries(max_retries);
        self.publish(routing_key, message).await
    }
}

pub struct RabbitMQConsumer {
    connection: Arc<RabbitMQConnection>,
    queue_name: String,
    routing_key: String,
}

impl RabbitMQConsumer {
    pub async fn new(
        connection: Arc<RabbitMQConnection>,
        queue_name: &str,
        routing_key: &str,
    ) -> Result<Self> {
        connection.declare_queue(queue_name, routing_key).await?;
        
        Ok(Self {
            connection,
            queue_name: queue_name.to_string(),
            routing_key: routing_key.to_string(),
        })
    }

    pub async fn consume<H>(&self, handler: H) -> Result<()>
    where
        H: MessageHandler + 'static,
    {
        let consumer: Consumer = self
            .connection
            .channel()
            .basic_consume(
                &self.queue_name,
                "",
                BasicConsumeOptions::default(),
                FieldTable::default(),
            )
            .await
            .context("Failed to create consumer")?;

        info!("Started consuming from queue: {}", self.queue_name);

        let mut consumer = consumer;
        while let Some(delivery) = consumer.next().await {
            match delivery {
                Ok(delivery) => {
                    match serde_json::from_slice::<QueueMessage>(&delivery.data) {
                        Ok(mut message) => {
                            match handler.handle(message.clone()).await {
                                Ok(_) => {
                                    if let Err(e) = delivery.ack(BasicAckOptions::default()).await {
                                        error!("Failed to ack message {}: {:?}", message.id, e);
                                    } else {
                                        info!("Successfully processed message {}", message.id);
                                    }
                                }
                                Err(e) => {
                                    error!("Handler failed for message {}: {:?}", message.id, e);
                                    
                                    let message_id = message.id.clone();
                                    if message.can_retry() {
                                        message.increment_retry();
                                        warn!("Retrying message {} (attempt {}/{})", 
                                              message_id, message.retry_count, message.max_retries);
                                        
                                        if let Err(retry_err) = self.retry_message(message).await {
                                            error!("Failed to requeue message for retry: {:?}", retry_err);
                                        }
                                    } else {
                                        warn!("Message {} exceeded max retries, sending to DLQ", message_id);
                                    }
                                    
                                    if let Err(nack_err) = delivery.nack(BasicNackOptions {
                                        requeue: false,
                                        ..Default::default()
                                    }).await {
                                        error!("Failed to nack message {}: {:?}", message_id, nack_err);
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            error!("Failed to deserialize message: {:?}", e);
                            if let Err(nack_err) = delivery.nack(BasicNackOptions {
                                requeue: false,
                                ..Default::default()
                            }).await {
                                error!("Failed to nack malformed message: {:?}", nack_err);
                            }
                        }
                    }
                }
                Err(e) => {
                    error!("Consumer error: {:?}", e);
                    break;
                }
            }
        }

        warn!("Consumer for queue {} stopped", self.queue_name);
        Ok(())
    }

    async fn retry_message(&self, message: QueueMessage) -> Result<()> {
        let payload = serde_json::to_vec(&message)?;
        
        self.connection
            .channel()
            .basic_publish(
                &self.connection.config().exchange_name,
                &self.routing_key,
                BasicPublishOptions::default(),
                &payload,
                BasicProperties::default()
                    .with_delivery_mode(2)
                    .with_message_id(message.id.into())
                    .with_timestamp(chrono::Utc::now().timestamp() as u64)
                    .with_content_type("application/json".into()),
            )
            .await?
            .await?;

        Ok(())
    }
}

pub struct RabbitMQManager {
    connection: Arc<RabbitMQConnection>,
}

impl RabbitMQManager {
    pub async fn new(config: RabbitMQConfig) -> Result<Self> {
        let connection = Arc::new(RabbitMQConnection::new(config).await?);
        Ok(Self { connection })
    }

    pub fn producer(&self) -> RabbitMQProducer {
        RabbitMQProducer::new(Arc::clone(&self.connection))
    }

    pub async fn consumer(&self, queue_name: &str, routing_key: &str) -> Result<RabbitMQConsumer> {
        RabbitMQConsumer::new(Arc::clone(&self.connection), queue_name, routing_key).await
    }

    pub async fn health_check(&self) -> Result<bool> {
        match self.connection.channel().basic_get("health_check_queue", BasicGetOptions::default()).await {
            Ok(_) => Ok(true),
            Err(_) => {
                match self.connection.channel().queue_declare(
                    "health_check_queue",
                    QueueDeclareOptions::default(),
                    FieldTable::default(),
                ).await {
                    Ok(_) => Ok(true),
                    Err(_) => Ok(false),
                }
            }
        }
    }

    pub async fn close(self) -> Result<()> {
        // If Arc::try_unwrap fails, it means there are other references to the connection
        // In that case, we can just drop our reference and let the connection close naturally
        match Arc::try_unwrap(self.connection) {
            Ok(connection) => {
                connection.close().await?;
                info!("RabbitMQ connection closed successfully");
            }
            Err(_) => {
                info!("RabbitMQ connection has multiple references, dropping our reference");
                // The connection will be closed when all references are dropped
            }
        }
        Ok(())
    }
}