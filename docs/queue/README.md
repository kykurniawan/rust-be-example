# RabbitMQ Queue Integration

A reusable, persistent messaging queue system built on RabbitMQ for the Backend API. This module provides reliable message processing with dead letter queues, automatic retries, and graceful error handling.

## Features

- **Persistent Messaging**: Messages survive broker restarts
- **Dead Letter Queues**: Failed messages are moved to DLQ after max retries
- **Automatic Retries**: Configurable retry mechanism with exponential backoff
- **Health Checks**: Built-in connection and queue health monitoring
- **Type Safety**: Full Rust type safety with serde serialization
- **Clean Architecture**: Follows the project's layered architecture pattern

## Quick Start

### 1. Environment Configuration

Add the following environment variables to your `.env` file:

```env
# RabbitMQ Configuration
RABBITMQ_URL=amqp://localhost:5672
RABBITMQ_EXCHANGE_NAME=main_exchange
RABBITMQ_DLX_EXCHANGE_NAME=dlx_exchange
RABBITMQ_PREFETCH_COUNT=10
```

### 2. Start RabbitMQ

Using Docker:
```bash
docker run -d --name rabbitmq-backend \
  -p 5672:5672 \
  -p 15672:15672 \
  -e RABBITMQ_DEFAULT_USER=admin \
  -e RABBITMQ_DEFAULT_PASS=password \
  rabbitmq:3-management
```

Or using Docker Compose:
```yaml
version: '3.8'
services:
  rabbitmq:
    image: rabbitmq:3-management
    container_name: rabbitmq-backend
    ports:
      - "5672:5672"
      - "15672:15672"
    environment:
      RABBITMQ_DEFAULT_USER: admin
      RABBITMQ_DEFAULT_PASS: password
    volumes:
      - rabbitmq_data:/var/lib/rabbitmq

volumes:
  rabbitmq_data:
```

### 3. Test the Connection

```bash
cargo run queue test
```

## Usage Examples

### Basic Message Publishing

```rust
use backend::infrastructure::queue::{RabbitMQManager, RabbitMQConfig, QueueMessage};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
struct WelcomeEmail {
    user_id: String,
    email: String,
    name: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = RabbitMQConfig::default();
    let manager = RabbitMQManager::new(config).await?;
    let producer = manager.producer();

    let email = WelcomeEmail {
        user_id: "user123".to_string(),
        email: "user@example.com".to_string(),
        name: "John Doe".to_string(),
    };

    // Simple publish
    producer.publish_json("email.welcome", &email).await?;

    // Publish with custom retry count
    producer.publish_with_retries("email.welcome", &email, 5).await?;

    Ok(())
}
```

### Message Consumption

```rust
use backend::infrastructure::queue::{MessageHandler, QueueMessage};
use async_trait::async_trait;

struct EmailHandler;

#[async_trait]
impl MessageHandler for EmailHandler {
    async fn handle(&self, message: QueueMessage) -> anyhow::Result<()> {
        let email: WelcomeEmail = serde_json::from_value(message.payload)?;
        
        // Process the email
        send_email(&email.email, &email.name).await?;
        
        Ok(())
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = RabbitMQConfig::default();
    let manager = RabbitMQManager::new(config).await?;
    
    let consumer = manager.consumer("email_queue", "email.welcome").await?;
    let handler = EmailHandler;

    // This will block and process messages
    consumer.consume(handler).await?;
    
    Ok(())
}
```

## CLI Commands

The integration includes several CLI commands for testing and management:

### Test Connection
```bash
cargo run queue test
```
Tests basic connectivity and message publishing.

### Health Check
```bash
cargo run queue health-check
```
Performs a comprehensive health check of the RabbitMQ connection.

### Run Example
```bash
cargo run queue example
```
Runs a complete example with both producer and consumer.

## Architecture Integration

### Application Layer Integration

Create application services that use the queue:

```rust
// src/application/services/notification_service.rs
use crate::infrastructure::queue::{RabbitMQProducer, QueueMessage};

pub struct NotificationService {
    queue_producer: RabbitMQProducer,
}

impl NotificationService {
    pub async fn send_welcome_email(&self, user_id: &str, email: &str) -> Result<()> {
        let message = WelcomeEmail {
            user_id: user_id.to_string(),
            email: email.to_string(),
            name: "User".to_string(),
        };

        self.queue_producer.publish_json("email.welcome", &message).await?;
        Ok(())
    }
}
```

### HTTP Handler Integration

Use queues in your API handlers:

```rust
// src/presentation/handlers/auth.rs
use axum::{Json, Extension};
use crate::infrastructure::queue::RabbitMQProducer;

pub async fn register_user(
    Extension(queue_producer): Extension<RabbitMQProducer>,
    Json(request): Json<RegisterRequest>,
) -> Result<Json<RegisterResponse>, AppError> {
    // Create user in database
    let user = create_user(&request).await?;
    
    // Queue welcome email
    let welcome_email = WelcomeEmail {
        user_id: user.id.to_string(),
        email: user.email.clone(),
        name: user.name.clone(),
    };
    
    queue_producer.publish_json("email.welcome", &welcome_email).await?;
    
    Ok(Json(RegisterResponse { user }))
}
```

## Message Types and Routing

### Recommended Routing Key Patterns

- `email.welcome` - Welcome emails for new users
- `email.password_reset` - Password reset emails
- `email.notification` - General notification emails
- `user.created` - User creation events
- `user.updated` - User update events
- `user.deleted` - User deletion events
- `payment.processed` - Payment processing events
- `audit.log` - Audit log entries

### Message Structure

All messages follow this structure:

```rust
pub struct QueueMessage {
    pub id: String,                                    // Unique message ID
    pub payload: serde_json::Value,                   // Your actual data
    pub retry_count: u32,                             // Current retry attempt
    pub max_retries: u32,                             // Maximum retry attempts
    pub created_at: chrono::DateTime<chrono::Utc>,    // Creation timestamp
}
```

## Error Handling and Monitoring

### Retry Logic

- Messages are automatically retried up to `max_retries` times
- Failed messages after max retries are sent to Dead Letter Queue
- Each queue has a corresponding `.dlq` queue for failed messages

### Dead Letter Queues

Failed messages are moved to DLQ with naming pattern: `{queue_name}.dlq`

Example:
- Main queue: `email_queue`
- Dead letter queue: `email_queue.dlq`

### Health Monitoring

```rust
let manager = RabbitMQManager::new(config).await?;

// Check if RabbitMQ is healthy
if manager.health_check().await? {
    println!("RabbitMQ is healthy");
} else {
    println!("RabbitMQ has issues");
}
```

## Best Practices

1. **Message Idempotency**: Ensure your message handlers can safely process the same message multiple times
2. **Error Handling**: Always handle errors gracefully in your message handlers
3. **Monitoring**: Monitor DLQ queues for failed messages
4. **Connection Management**: Reuse the RabbitMQManager instance across your application
5. **Graceful Shutdown**: Always call `manager.close()` during application shutdown

## Configuration Options

```rust
pub struct RabbitMQConfig {
    pub url: String,                    // RabbitMQ connection URL
    pub exchange_name: String,          // Main exchange name
    pub dead_letter_exchange: String,   // Dead letter exchange name
    pub prefetch_count: u16,            // Number of unacked messages per consumer
}
```

## Troubleshooting

### Connection Issues
- Ensure RabbitMQ is running and accessible
- Check firewall settings
- Verify connection URL format: `amqp://username:password@host:port/vhost`

### Message Processing Issues
- Check handler implementation for panics
- Verify message deserialization
- Monitor application logs for error details

### Performance Issues
- Adjust `prefetch_count` based on your processing capacity
- Monitor queue lengths in RabbitMQ management UI
- Consider scaling consumers horizontally

## Integration with Existing Job System

This RabbitMQ integration complements the existing `tokio-cron-scheduler` system:

- **Cron Jobs**: Use for scheduled, time-based tasks
- **RabbitMQ Queues**: Use for event-driven, asynchronous message processing

Both systems can coexist and even interact with each other as needed.