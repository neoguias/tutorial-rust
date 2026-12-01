//! La tarea y las operaciones sobre una lista de tareas.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::AppError;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
}

impl Task {
    pub fn new(id: u32, title: String) -> Task {
        Task {
            id,
            title,
            done: false,
        }
    }

    pub fn complete(&mut self) {
        self.done = true;
    }
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mark = if self.done { "x" } else { " " };
        write!(f, "{}. [{}] {}", self.id, mark, self.title)
    }
}

/// Añade una tarea al final y devuelve su número.
pub fn add(tasks: &mut Vec<Task>, title: String) -> u32 {
    let id = next_id(tasks);
    tasks.push(Task::new(id, title));
    id
}

// El número nuevo es el mayor que hay más uno, así nunca choca con uno existente.
fn next_id(tasks: &[Task]) -> u32 {
    tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1
}

/// Marca como hecha la tarea con ese número.
pub fn complete(tasks: &mut [Task], id: u32) -> Result<(), AppError> {
    let task = tasks
        .iter_mut()
        .find(|task| task.id == id)
        .ok_or(AppError::NotFound(id))?;
    task.complete();
    Ok(())
}

/// Borra la tarea con ese número.
pub fn remove(tasks: &mut Vec<Task>, id: u32) -> Result<(), AppError> {
    let position = tasks
        .iter()
        .position(|task| task.id == id)
        .ok_or(AppError::NotFound(id))?;
    tasks.remove(position);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Task> {
        let mut tasks = Vec::new();
        add(&mut tasks, String::from("Comprar pan"));
        add(&mut tasks, String::from("Llamar a Marta"));
        tasks
    }

    #[test]
    fn add_assigns_consecutive_ids() {
        let tasks = sample();
        assert_eq!(tasks[0].id, 1);
        assert_eq!(tasks[1].id, 2);
    }

    #[test]
    fn complete_marks_the_task_as_done() {
        let mut tasks = sample();
        complete(&mut tasks, 2).unwrap();
        assert!(!tasks[0].done);
        assert!(tasks[1].done);
    }

    #[test]
    fn complete_fails_when_the_task_does_not_exist() {
        let mut tasks = sample();
        let result = complete(&mut tasks, 9);
        assert!(matches!(result, Err(AppError::NotFound(9))));
    }

    #[test]
    fn remove_deletes_only_that_task() {
        let mut tasks = sample();
        remove(&mut tasks, 1).unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "Llamar a Marta");
    }

    #[test]
    fn a_new_id_never_repeats_one_that_is_still_in_use() {
        let mut tasks = sample();
        remove(&mut tasks, 1).unwrap();
        let id = add(&mut tasks, String::from("Pagar la luz"));
        assert_eq!(id, 3);
    }
}
