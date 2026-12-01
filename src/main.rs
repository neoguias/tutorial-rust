//! Gestor de tareas para la terminal: `tareas add`, `list`, `done` y `remove`.

mod error;
mod storage;
mod task;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use error::AppError;
use task::Task;

// La definición de la línea de comandos: clap genera de aquí el análisis de argumentos y la ayuda.
#[derive(Parser)]
#[command(name = "tareas", version, about = "Gestor de tareas para la terminal")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Añade una tarea nueva")]
    Add {
        #[arg(help = "Texto de la tarea")]
        title: String,
    },
    #[command(about = "Muestra todas las tareas")]
    List,
    #[command(about = "Marca una tarea como hecha")]
    Done {
        #[arg(help = "Número de la tarea")]
        id: u32,
    },
    #[command(about = "Borra una tarea")]
    Remove {
        #[arg(help = "Número de la tarea")]
        id: u32,
    },
}

fn print_tasks(tasks: &[Task]) {
    if tasks.is_empty() {
        println!("No hay tareas.");
    }
    for task in tasks {
        println!("{task}");
    }
}

// El archivo de tareas es `tareas.json` en la carpeta actual, salvo que `TAREAS_FILE` diga otro.
fn file_path() -> PathBuf {
    let name = env::var("TAREAS_FILE").unwrap_or_else(|_| String::from("tareas.json"));
    PathBuf::from(name)
}

// Carga la lista, aplica el comando y guarda. La lista pertenece a esta función hasta que termina.
fn run(command: Command) -> Result<(), AppError> {
    let path = file_path();
    let mut tasks = storage::load(&path)?;

    match command {
        Command::Add { title } => {
            let id = task::add(&mut tasks, title);
            storage::save(&path, &tasks)?;
            println!("Tarea {id} añadida.");
        }
        Command::List => print_tasks(&tasks),
        Command::Done { id } => {
            task::complete(&mut tasks, id)?;
            storage::save(&path, &tasks)?;
            println!("Tarea {id} hecha.");
        }
        Command::Remove { id } => {
            task::remove(&mut tasks, id)?;
            storage::save(&path, &tasks)?;
            println!("Tarea {id} borrada.");
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli.command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
