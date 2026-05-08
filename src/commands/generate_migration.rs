use std::fs;
use std::path::Path;
use anyhow::{Result, Context};
use chrono::Utc;
use clap::Args;
use tracing::info;

#[derive(Args)]
pub struct GenerateMigrationCommand {
    /// Name of the migration (e.g., "create_posts_table")
    name: String,
    
    /// Custom migrations directory (defaults to "./migrations")
    #[arg(long, default_value = "./migrations")]
    dir: String,
}

impl GenerateMigrationCommand {
    pub async fn execute(self) -> Result<()> {
        let timestamp = generate_timestamp();
        let migration_name = format!("{}_{}.sql", timestamp, self.name);
        let migration_path = Path::new(&self.dir).join(&migration_name);
        
        // Ensure migrations directory exists
        fs::create_dir_all(&self.dir)
            .with_context(|| format!("Failed to create migrations directory: {}", self.dir))?;
        
        // Check if file already exists
        if migration_path.exists() {
            return Err(anyhow::anyhow!(
                "Migration file already exists: {}",
                migration_path.display()
            ));
        }
        
        // Generate migration content
        let content = generate_migration_template(&self.name);
        
        // Write the migration file
        fs::write(&migration_path, content)
            .with_context(|| format!("Failed to write migration file: {}", migration_path.display()))?;
        
        info!("✅ Created migration: {}", migration_path.display());
        info!("📝 Edit the file to add your database changes");
        
        Ok(())
    }
}

pub async fn run_generate_migration(cmd: GenerateMigrationCommand) -> Result<()> {
    cmd.execute().await
}

fn generate_timestamp() -> String {
    Utc::now().format("%Y%m%d%H%M%S").to_string()
}

fn generate_migration_template(name: &str) -> String {
    let description = format_description(name);
    
    format!(
        r#"-- {}
-- Created at: {}

-- Add your UP migration here
-- Example:
-- CREATE TABLE example (
--     id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
--     name VARCHAR(255) NOT NULL,
--     created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
-- );

-- Uncomment to add indexes:
-- CREATE INDEX idx_example_name ON example (name);

-- Uncomment to add comments:
-- COMMENT ON TABLE example IS 'Description of what this table stores';
"#,
        description,
        Utc::now().format("%Y-%m-%d %H:%M:%S UTC")
    )
}

fn format_description(name: &str) -> String {
    // Convert snake_case to Title Case for description
    name.split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_format_description() {
        assert_eq!(format_description("create_users_table"), "Create Users Table");
        assert_eq!(format_description("add_email_index"), "Add Email Index");
        assert_eq!(format_description("drop_old_column"), "Drop Old Column");
    }
    
    #[test]
    fn test_generate_timestamp() {
        let timestamp = generate_timestamp();
        assert_eq!(timestamp.len(), 14); // YYYYMMDDHHMMSS
        assert!(timestamp.chars().all(|c| c.is_ascii_digit()));
    }
}