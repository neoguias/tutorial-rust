//! Lectura y escritura de la lista de tareas en un archivo JSON.

use std::fs;
use std::path::Path;

use crate::error::AppError;
use crate::task::Task;

/// Lee las tareas del archivo. Si el archivo no existe todavía, la lista está vacía.
pub fn load(path: &Path) -> Result<Vec<Task>, AppError> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(path)?;
    let tasks = serde_json::from_str(&content)?;
    Ok(tasks)
}

/// Escribe la lista completa en el archivo, con sangrías para poder leerlo a mano.
pub fn save(path: &Path, tasks: &[Task]) -> Result<(), AppError> {
    let content = serde_json::to_string_pretty(tasks)?;
    fs::write(path, content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("tareas-{}-{name}.json", std::process::id()))
    }

    #[test]
    fn a_missing_file_loads_as_an_empty_list() {
        let path = temp_path("missing");
        let tasks = load(&path).unwrap();
        assert!(tasks.is_empty());
    }

    #[test]
    fn saved_tasks_load_back_identical() {
        let path = temp_path("roundtrip");
        let mut tasks = vec![Task::new(1, String::from("Comprar pan"))];
        tasks.push(Task::new(2, String::from("Llamar a Marta")));
        tasks[1].complete();

        save(&path, &tasks).unwrap();
        let loaded = load(&path).unwrap();
        fs::remove_file(&path).unwrap();

        assert_eq!(loaded, tasks);
    }

    #[test]
    fn invalid_json_is_reported_as_a_json_error() {
        let path = temp_path("invalid");
        fs::write(&path, "esto no es json").unwrap();
        let result = load(&path);
        fs::remove_file(&path).unwrap();

        assert!(matches!(result, Err(AppError::Json(_))));
    }
}
