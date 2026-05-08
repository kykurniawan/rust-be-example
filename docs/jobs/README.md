# Job Processing Systems Guide

Your backend now has **two complementary job processing systems**:

1. **Background Jobs** - Time-based scheduled tasks (cron-style)
2. **RabbitMQ Queues** - Event-driven persistent message processing

## When to Use Which System

### 🕐 Use Background Jobs (Cron) For:
- **Time-based tasks**: Daily reports, weekly cleanups, hourly health checks
- **Maintenance tasks**: Database cleanup, log rotation, cache clearing
- **Recurring operations**: Data synchronization, backup tasks
- **System monitoring**: Health checks, metric collection

### 📨 Use RabbitMQ Queues For:
- **Event-driven tasks**: User registration emails, payment processing
- **API-triggered jobs**: File uploads, image processing, data imports
- **High-volume tasks**: Bulk email sending, batch processing
- **Critical tasks**: Tasks that must not be lost (persistent)
- **Scalable tasks**: Tasks that need multiple workers

## Architecture Patterns

### Pattern 1: Independent Systems
```rust
// Cron job for scheduled maintenance
scheduler.add_job("0 2 * * *", || {
    cleanup_expired_sessions()
}).await?;

// RabbitMQ for user events
producer.publish_json("user.registered", &new_user).await?;
```

### Pattern 2: Hybrid Approach (Recommended)
```rust
// Cron triggers RabbitMQ for persistent scheduled tasks
scheduler.add_job("0 9 * * *", || {
    rabbitmq_producer.publish_json("reports.daily", &report_config).await
}).await?;

// Direct RabbitMQ for immediate events
producer.publish_json("email.welcome", &user_data).await?;
```

### Pattern 3: Migration Strategy
Gradually move critical jobs from cron to RabbitMQ while keeping time-based scheduling.

## Usage Examples

### Basic Cron Job Setup
```rust
use backend::infrastructure::jobs::BackgroundJobScheduler;

let scheduler = BackgroundJobScheduler::new().await?;
scheduler.start().await?;

// Daily cleanup at 2 AM
scheduler.add_job("0 2 * * *", || {
    async {
        cleanup_expired_tokens().await?;
        cleanup_old_logs().await?;
        Ok(())
    }
}).await?;

// Hourly health check
scheduler.add_job("0 * * * *", || {
    async {
        check_database_health().await?;
        check_external_services().await?;
        Ok(())
    }
}).await?;
```

### Basic RabbitMQ Queue Setup
```rust
use backend::infrastructure::queue::{RabbitMQManager, MessageHandler};

let manager = RabbitMQManager::new(config).await?;
let producer = manager.producer();

// Publish events
producer.publish_json("user.created", &user).await?;
producer.publish_json("email.send", &email_data).await?;

// Consume events
let consumer = manager.consumer("user_queue", "user.created").await?;
consumer.consume(UserEventHandler).await?;
```

### Hybrid System Setup
```rust
use backend::infrastructure::jobs::{HybridJobManager, ReportHandler, CleanupHandler};

// Initialize hybrid manager
let rabbitmq_producer = manager.producer();
let (hybrid_manager, job_receiver) = HybridJobManager::new(rabbitmq_producer).await?;

// Start cron scheduler
hybrid_manager.start().await?;

// Start in-memory job worker
let job_worker = JobWorker::new(job_receiver);
tokio::spawn(async move {
    job_worker.start(handle_immediate_job).await
});

// Start RabbitMQ consumers
let report_consumer = manager.consumer("reports_queue", "reports.daily").await?;
tokio::spawn(async move {
    report_consumer.consume(ReportHandler).await
});

// API usage - immediate job
hybrid_manager.enqueue_immediate(JobType::Notification, notification_data).await?;

// API usage - persistent job  
hybrid_manager.enqueue_persistent("email.send", &email_data).await?;
```

## Job Types and Routing

### Background Jobs (Cron Expression Guide)
```rust
// Every minute
"* * * * *"

// Every hour at minute 0
"0 * * * *"

// Daily at 2:30 AM
"30 2 * * *"

// Weekly on Sunday at 3 AM
"0 3 * * 0"

// Monthly on 1st at midnight
"0 0 1 * *"

// Workdays at 9 AM
"0 9 * * 1-5"
```

### RabbitMQ Routing Keys
```rust
// User events
"user.created"      // New user registration
"user.updated"      // User profile changes
"user.deleted"      // User account deletion

// Email events
"email.welcome"     // Welcome emails
"email.reset"       // Password reset
"email.notification" // General notifications

// System events
"reports.daily"     // Daily reports
"reports.weekly"    // Weekly reports
"maintenance.cleanup" // Cleanup tasks
"monitoring.alert"  // System alerts
```

## Integration in Application Layers

### 1. Application Service Layer
```rust
// src/application/services/user_service.rs
pub struct UserService {
    user_repository: Arc<dyn UserRepository>,
    rabbitmq_producer: Arc<RabbitMQProducer>,
}

impl UserService {
    pub async fn create_user(&self, request: CreateUserRequest) -> Result<User> {
        // Create user in database
        let user = self.user_repository.create(request).await?;
        
        // Trigger welcome email via RabbitMQ
        self.rabbitmq_producer.publish_json("user.created", &user).await?;
        
        Ok(user)
    }
}
```

### 2. HTTP Handler Integration
```rust
// src/presentation/handlers/auth.rs
pub async fn register(
    Extension(rabbitmq): Extension<Arc<RabbitMQProducer>>,
    Json(request): Json<RegisterRequest>,
) -> Result<Json<User>> {
    let user = create_user(request).await?;
    
    // Send welcome email
    rabbitmq.publish_json("email.welcome", &WelcomeEmail {
        user_id: user.id,
        email: user.email.clone(),
        name: user.name.clone(),
    }).await?;
    
    Ok(Json(user))
}
```

### 3. Domain Event Integration
```rust
// src/domain/events/user_events.rs
#[derive(Serialize)]
pub struct UserCreatedEvent {
    pub user_id: Uuid,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

// In your service
pub async fn handle_user_creation(&self, user: &User) -> Result<()> {
    let event = UserCreatedEvent {
        user_id: user.id,
        email: user.email.clone(),
        created_at: user.created_at,
    };
    
    self.event_publisher.publish("user.created", &event).await
}
```

## Configuration and Environment Variables

Add to your `.env`:
```env
# Background Jobs
ENABLE_BACKGROUND_JOBS=true
LOG_CLEANUP_SCHEDULE="0 2 * * *"
HEALTH_CHECK_SCHEDULE="0 */6 * * *"

# RabbitMQ (already configured)
RABBITMQ_URL=amqp://root:@passWORD1@localhost:5672
RABBITMQ_EXCHANGE_NAME=main_exchange
RABBITMQ_DLX_EXCHANGE_NAME=dlx_exchange
RABBITMQ_PREFETCH_COUNT=10
```

## Monitoring and Observability

### Logging Best Practices
```rust
// Background jobs
info!("Starting scheduled cleanup job");
warn!("Cleanup job found {} expired items", count);
error!("Cleanup job failed: {:?}", error);

// RabbitMQ jobs
info!("Processing message {} from queue {}", message.id, queue_name);
warn!("Message {} failed, retrying ({}/{})", message.id, retry, max_retries);
error!("Message {} sent to DLQ after {} failures", message.id, max_retries);
```

### Health Checks
```rust
// Check background job scheduler
if scheduler.is_running() {
    health_status.background_jobs = "healthy";
}

// Check RabbitMQ connection
if rabbitmq_manager.health_check().await? {
    health_status.message_queue = "healthy";
}
```

## Migration Strategy

If you want to gradually migrate from in-memory jobs to RabbitMQ:

### Phase 1: Keep Both Systems
- Use cron for time-based tasks
- Use RabbitMQ for new event-driven tasks

### Phase 2: Hybrid Approach
- Make cron jobs trigger RabbitMQ messages
- Keep immediate processing in-memory

### Phase 3: Full Migration
- Move all critical jobs to RabbitMQ
- Keep only pure scheduling in cron

## Best Practices

1. **Use the right tool for the job**:
   - Cron: Time-based, system maintenance
   - RabbitMQ: Event-driven, user-triggered

2. **Handle failures gracefully**:
   - Cron jobs: Log errors, continue running
   - RabbitMQ: Use retries and dead letter queues

3. **Monitor both systems**:
   - Track job execution times
   - Monitor queue lengths
   - Alert on failures

4. **Test thoroughly**:
   - Unit test job handlers
   - Integration test job scheduling
   - Load test message processing

Your systems are now complementary and can work together to handle all your background processing needs!