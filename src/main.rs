use clap::{Parser, Subcommand};
use heck::{
    ToKebabCase, ToLowerCamelCase, ToPascalCase, ToShoutyKebabCase, ToShoutySnakeCase, ToSnakeCase,
    ToTitleCase, ToTrainCase,
};
use std::io::{self, IsTerminal, Read};

#[derive(Parser)]
#[command(name = "caser")]
#[command(about = "Convert strings to any case. Input format is detected automatically.", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    #[command(alias = "lower-camel")]
    Camel {
        input: Option<String>,
    },
    #[command(alias = "upper-camel")]
    Pascal {
        input: Option<String>,
    },
    Snake {
        input: Option<String>,
    },
    Kebab {
        input: Option<String>,
    },
    #[command(alias = "env", alias = "screaming-snake")]
    ScreamingSnake {
        input: Option<String>,
    },
    Title {
        input: Option<String>,
    },
    Train {
        input: Option<String>,
    },
    #[command(alias = "shouty-kebab")]
    ShoutyKebab {
        input: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    // FIX: We explicitly annotate the type here: (Option<String>, fn(&str) -> String)
    // This tells Rust to treat all the closures as function pointers, effectively unifying their types.
    let (input_opt, converter): (Option<String>, fn(&str) -> String) = match cli.command {
        Commands::Camel { input } => (input, |s| s.to_lower_camel_case()),
        Commands::Pascal { input } => (input, |s| s.to_pascal_case()),
        Commands::Snake { input } => (input, |s| s.to_snake_case()),
        Commands::Kebab { input } => (input, |s| s.to_kebab_case()),
        Commands::ScreamingSnake { input } => (input, |s| s.to_shouty_snake_case()),
        Commands::Title { input } => (input, |s| s.to_title_case()),
        Commands::Train { input } => (input, |s| s.to_train_case()),
        Commands::ShoutyKebab { input } => (input, |s| s.to_shouty_kebab_case()),
    };

    let content = match input_opt {
        Some(text) => text,
        None => {
            if io::stdin().is_terminal() {
                eprintln!("Error: No input provided via argument or pipe.");
                eprintln!("Usage: caser <COMMAND> <INPUT> or echo <INPUT> | caser <COMMAND>");
                std::process::exit(1);
            }

            let mut buffer = String::new();
            io::stdin()
                .read_to_string(&mut buffer)
                .expect("Failed to read from stdin");
            buffer.trim().to_string()
        }
    };

    println!("{}", converter(&content));
}
