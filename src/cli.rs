use clap::Parser;

/// find-pid - Find processes by port or name
#[derive(Parser, Debug)]
#[command(name = "find-pid")]
#[command(about = "Find processes by port or name")]
pub struct Cli {
    /// Port number to search for
    #[arg(short, long)]
    pub port: Option<u16>,

    /// Keyword to search in process name
    #[arg(short, long)]
    pub name: Option<String>,

    /// Kill found processes (with confirmation)
    #[arg(short, long)]
    pub kill: bool,

    /// Auto-approve kill without confirmation
    #[arg(short, long)]
    pub yes: bool,
}

impl Cli {
    /// Check if any search criteria is provided
    pub fn has_search_criteria(&self) -> bool {
        self.port.is_some() || self.name.is_some()
    }
}
