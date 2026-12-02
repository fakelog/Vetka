#![allow(dead_code)]
//! Approved daily-task set for Vetka M9: a 'done in Vetka' tracker.
//!
//! The M9 DoD requires that all approved daily tasks are done in Vetka. This
//! module owns the approved-task registry and a per-task "done in Vetka"
//! flag. A task marked done is recorded (never a silent no-op).

/// An approved daily task.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DailyTask {
    /// Stable task id.
    pub id: String,
    /// Human-readable description.
    pub description: String,
    /// Whether it was done in Vetka.
    pub done_in_vetka: bool,
}

/// The approved daily-task set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DailyTaskSet {
    tasks: Vec<DailyTask>,
}

impl DailyTaskSet {
    /// The canonical approved daily-task set (M9 DoD).
    pub fn approved() -> Self {
        DailyTaskSet {
            tasks: vec![
                DailyTask {
                    id: "reset_password".into(),
                    description: "Сброс пароля пользователя".into(),
                    done_in_vetka: false,
                },
                DailyTask {
                    id: "unlock_account".into(),
                    description: "Разблокировка учётной записи".into(),
                    done_in_vetka: false,
                },
                DailyTask {
                    id: "set_enabled".into(),
                    description: "Включение/отключение учётной записи".into(),
                    done_in_vetka: false,
                },
                DailyTask {
                    id: "move_entry".into(),
                    description: "Перемещение объекта".into(),
                    done_in_vetka: false,
                },
                DailyTask {
                    id: "edit_attributes".into(),
                    description: "Правка атрибутов объекта".into(),
                    done_in_vetka: false,
                },
            ],
        }
    }

    /// Mark a task `id` as done in Vetka. Unknown id is surfaced (returns the
    /// id), never silently accepted.
    pub fn mark_done(&mut self, id: &str) -> Option<String> {
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
            task.done_in_vetka = true;
            None
        } else {
            Some(id.into())
        }
    }

    /// Number of tasks.
    pub fn task_count(&self) -> usize {
        self.tasks.len()
    }

    /// Number of tasks marked done in Vetka.
    pub fn completed_count(&self) -> usize {
        self.tasks.iter().filter(|t| t.done_in_vetka).count()
    }

    /// True when every approved task is done in Vetka (M9 DoD).
    pub fn all_done_in_vetka(&self) -> bool {
        self.tasks.iter().all(|t| t.done_in_vetka)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approved_set_counts_five_tasks() {
        let set = DailyTaskSet::approved();
        assert_eq!(set.task_count(), 5);
        assert!(!set.all_done_in_vetka());
    }

    #[test]
    fn mark_done_flips_flag_and_all_done_when_every_task_marked() {
        let mut set = DailyTaskSet::approved();
        for task in set.tasks.clone() {
            set.mark_done(&task.id);
        }
        assert_eq!(set.completed_count(), 5);
        assert!(set.all_done_in_vetka());
    }

    #[test]
    fn all_done_in_vetka_is_false_until_every_approved_task_is_done() {
        let mut set = DailyTaskSet::approved();
        assert!(!set.all_done_in_vetka());
        for task in set.tasks.clone().into_iter().take(4) {
            assert!(set.mark_done(&task.id).is_none());
            assert!(!set.all_done_in_vetka());
        }
        let last = set
            .tasks
            .iter()
            .find(|t| !t.done_in_vetka)
            .unwrap()
            .id
            .clone();
        assert!(set.mark_done(&last).is_none());
        assert_eq!(set.completed_count(), set.task_count());
        assert!(set.all_done_in_vetka());
    }

    #[test]
    fn mark_done_unknown_task_is_surfaced_not_silent() {
        let mut set = DailyTaskSet::approved();
        let unknown = set.mark_done("no_such_task");
        assert_eq!(unknown, Some("no_such_task".into()));
        assert!(!set.all_done_in_vetka());
    }
}
