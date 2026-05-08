use backend::commands::{run_background, run_migrate, run_server, run_worker, run_generate_migration, QueueCommand, EmailWorkerCommand, GenerateMigrationCommand};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "backend")]
#[command(about = "Backend API server with separate commands for different operations")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Start the API server")]
    Server,
    #[command(about = "Run database migrations")]
    Migrate,
    #[command(about = "Generate a new migration file")]
    GenerateMigration(GenerateMigrationCommand),
    #[command(about = "Start the background job scheduler")]
    Background,
    #[command(about = "Start the job worker")]
    Worker,
    #[command(about = "RabbitMQ queue operations")]
    Queue(QueueCommand),
    #[command(about = "Email queue worker operations")]
    Email(EmailWorkerCommand),
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Server => run_server().await,
        Commands::Migrate => run_migrate().await,
        Commands::GenerateMigration(cmd) => run_generate_migration(cmd).await,
        Commands::Background => run_background().await,
        Commands::Worker => run_worker().await,
        Commands::Queue(queue_cmd) => queue_cmd.execute().await,
        Commands::Email(email_cmd) => email_cmd.execute().await,
    }
}
