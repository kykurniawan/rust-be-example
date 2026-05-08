# Getting Started

## Prerequisites

- Rust 1.70+ with Cargo
- PostgreSQL 13+
- Docker (optional, for database)

## Environment Setup

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd backend
   ```

2. **Copy environment file**
   ```bash
   cp .env.example .env
   ```

3. **Configure environment variables**
   Edit `.env` file with your settings:
   ```env
   # Database
   DATABASE_HOST=localhost
   DATABASE_PORT=5432
   DATABASE_USERNAME=postgres
   DATABASE_PASSWORD=your_password
   DATABASE_NAME=backend_db
   
   # JWT Secrets (generate secure secrets for production)
   JWT_ACCESS_TOKEN_SECRET=your-secret-key
   JWT_REFRESH_TOKEN_SECRET=your-refresh-secret-key
   
   # Email (configure with your SMTP provider)
   SMTP_HOST=smtp.gmail.com
   SMTP_USERNAME=your-email@gmail.com
   SMTP_PASSWORD=your-app-password
   FROM_EMAIL=your-email@gmail.com
   ```

4. **Setup PostgreSQL database**
   
   Using Docker:
   ```bash
   docker run --name postgres-backend \
     -e POSTGRES_USER=postgres \
     -e POSTGRES_PASSWORD=your_password \
     -e POSTGRES_DB=backend_db \
     -p 5432:5432 \
     -d postgres:15
   ```
   
   Or install PostgreSQL locally and create the database:
   ```sql
   CREATE DATABASE backend_db;
   ```

5. **Install dependencies and run migrations**
   ```bash
   cargo build
   cargo run
   ```
   
   Migrations will run automatically on startup.

## Running the Application

### Development Mode
```bash
cargo run
```

The server will start on `http://localhost:3000` by default.

### With Auto-reload (using cargo-watch)
```bash
cargo install cargo-watch
cargo watch -x run
```

## API Testing

### Using curl

**Register a new user:**
```bash
curl -X POST http://localhost:3000/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "password": "password123"
  }'
```

**Login:**
```bash
curl -X POST http://localhost:3000/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "password": "password123"
  }'
```

**Get current user (requires token):**
```bash
curl -X GET http://localhost:3000/api/auth/me \
  -H "Authorization: Bearer YOUR_ACCESS_TOKEN"
```

### Using HTTP files

Create test requests in `tests/` directory or use tools like:
- Postman
- Insomnia
- VS Code REST Client

## Project Structure

```
src/
├── main.rs                 # Application entry point
├── lib.rs                  # Library root
├── config/                 # Configuration management
│   ├── settings.rs         # Environment settings
│   ├── database.rs         # Database configuration
│   └── logging.rs          # Logging setup
├── domain/                 # Domain layer
│   ├── entities/           # Business entities
│   ├── repositories/       # Repository interfaces
│   └── services/          # Domain services
├── application/           # Application layer
│   ├── auth/              # Authentication services
│   ├── dto/               # Data transfer objects
│   ├── errors.rs          # Error types
│   └── services/          # Application services
├── infrastructure/        # Infrastructure layer
│   ├── database/          # Database implementations
│   ├── repositories/      # Repository implementations
│   ├── email/             # Email service
│   └── jobs/              # Background job processing
└── presentation/          # Presentation layer
    ├── handlers/          # HTTP handlers
    ├── middlewares/       # HTTP middlewares
    ├── routes/            # Route definitions
    └── responses/         # Response helpers
```

## Available Commands

- `cargo run` - Run the application
- `cargo test` - Run tests
- `cargo build` - Build the application
- `cargo check` - Check for compilation errors
- `cargo clippy` - Run linter
- `cargo fmt` - Format code

## Next Steps

1. Explore the API documentation at `docs/api/openapi.yaml`
2. Review the database schema at `docs/database/schema.dbml`
3. Check the architecture documentation in `docs/architecture/`
4. Start implementing your business features!

## Troubleshooting

### Database Connection Issues
- Ensure PostgreSQL is running
- Verify connection credentials in `.env`
- Check if the database exists

### JWT Token Issues
- Ensure JWT secrets are set in `.env`
- Check token expiration times
- Verify token format in Authorization header

### Email Issues
- Configure SMTP settings correctly
- For Gmail, use App Passwords instead of regular password
- Check firewall/network restrictions