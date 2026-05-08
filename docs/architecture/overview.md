# Backend API Architecture Overview

## Introduction

The Backend API is a monolithic REST API service built with Rust, designed using clean architecture principles with clear separation of concerns through layered architecture. The system provides user authentication, background job processing, email services, and a solid foundation for future feature expansion.

## Core Technologies

- **Language**: Rust 2021 Edition
- **Web Framework**: Axum (async web framework)
- **Database**: PostgreSQL with SQLx (async SQL toolkit)
- **Authentication**: JWT (JSON Web Tokens) with access/refresh token pattern
- **Background Jobs**: Tokio Cron Scheduler + custom job queue
- **Email**: Lettre SMTP client
- **Logging**: Tracing with structured logging
- **Configuration**: Environment variables with dotenv

## System Architecture

### Layered Architecture

The application follows a strict layered architecture pattern:

```
┌─────────────────────────────┐
│     Presentation Layer      │  ← HTTP handlers, middlewares, routes
├─────────────────────────────┤
│     Application Layer       │  ← Business logic, services, DTOs
├─────────────────────────────┤
│     Domain Layer            │  ← Entities, repositories, value objects
├─────────────────────────────┤
│     Infrastructure Layer    │  ← Database, email, external services
└─────────────────────────────┘
```

### Layer Responsibilities

#### Presentation Layer (`src/presentation/`)
- **Handlers**: HTTP request/response handling
- **Middlewares**: Authentication, logging, CORS
- **Routes**: API route definitions and grouping
- **Responses**: Standardized response formats

#### Application Layer (`src/application/`)
- **Services**: Business logic implementation
- **DTOs**: Data Transfer Objects for API contracts
- **Authentication**: JWT service, password hashing
- **Errors**: Centralized error handling and types

#### Domain Layer (`src/domain/`)
- **Entities**: Core business entities (User, etc.)
- **Repositories**: Abstract repository interfaces
- **Services**: Domain services and business rules
- **Value Objects**: Domain-specific value types

#### Infrastructure Layer (`src/infrastructure/`)
- **Database**: Connection management, migrations
- **Repositories**: Concrete repository implementations
- **Email**: SMTP email service implementation
- **Jobs**: Background job scheduling and processing

## Key Design Patterns

### Repository Pattern
Abstracts data access through interfaces in the domain layer, with concrete implementations in infrastructure.

### Dependency Injection
Services are injected through constructor parameters, enabling testability and loose coupling.

### Soft Delete Pattern
All entities support soft deletion using `deleted_at` timestamp instead of physical deletion.

### Error Handling
Centralized error handling with custom error types that implement `IntoResponse` for HTTP responses.

### Background Jobs
Asynchronous job processing for non-blocking operations like email sending.

## Security Features

### Authentication
- JWT-based authentication with separate access and refresh tokens
- Access tokens: Short-lived (15 minutes default)
- Refresh tokens: Long-lived (7 days default)
- Password hashing using bcrypt with default cost

### Authorization
- Middleware-based route protection
- User context injection for authenticated routes
- Role-based access control ready (extensible)

### Data Protection
- Environment-based configuration
- Secure password hashing
- SQL injection prevention through SQLx
- Input validation and sanitization

## Scalability Considerations

### Database
- Connection pooling for efficient resource usage
- Indexed queries for performance
- UUID primary keys for distributed systems
- Migration-based schema evolution

### Background Processing
- Non-blocking job queue for async operations
- Cron-based scheduled tasks
- Error handling and retry mechanisms

### Monitoring
- Structured logging with tracing
- Request/response logging middleware
- Error tracking and reporting

## Configuration Management

The application uses environment-based configuration with the following structure:

- **Database**: Connection settings, pool configuration
- **Application**: Host, port, environment settings
- **JWT**: Token secrets and expiration times
- **Email**: SMTP configuration and credentials

## Development Workflow

### Database Migrations
- SQL-based migrations in `migrations/` directory
- Automatic migration on application startup
- Version-controlled schema changes

### Testing Strategy
- Unit tests for business logic
- Integration tests for repository layer
- API tests for endpoints
- Mock implementations for external services

This architecture provides a solid foundation for building scalable, maintainable backend services while following Rust best practices and clean architecture principles.