//! El error de la aplicación, con un texto en español para cada caso.

use std::fmt;

/// Todo lo que puede salir mal en el programa.
#[derive(Debug)]
pub enum AppError {
    NotFound(u32),
    Io(std::io::Error),
    Json(serde_json::Error),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AppError::NotFound(id) => write!(f, "No existe la tarea {id}"),
            AppError::Io(error) => write!(f, "No se pudo acceder al archivo de tareas: {error}"),
            AppError::Json(error) => {
                write!(f, "El archivo de tareas no es un JSON válido: {error}")
            }
        }
    }
}

impl std::error::Error for AppError {}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> AppError {
        AppError::Io(error)
    }
}

impl From<serde_json::Error> for AppError {
    fn from(error: serde_json::Error) -> AppError {
        AppError::Json(error)
    }
}
