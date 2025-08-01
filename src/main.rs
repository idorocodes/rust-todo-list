#[derive(Debug)]
enum TaskStatus {
    Pending,
    Running,
    Completed,
}

#[derive(Debug)]
enum TaskType {
    Coding,
    Any,
}

struct Tasks {
    name: String,
    #[allow(dead_code)]
    task_detail: String,
    status: TaskStatus,
    #[allow(dead_code)]
    task_type: TaskType,
}

impl Tasks {
    fn new(task_name: &str, task_detail: &str, task_type: &str) -> Self {
        Self {
            name: task_name.to_string(),
            task_detail: task_detail.to_string(),
            status: TaskStatus::Pending,
            task_type: match task_type {
                "Coding" => TaskType::Coding,
                _ => TaskType::Any,
            },
        }
    }

    #[allow(dead_code)]
    fn set_to_run(&mut self) {
        self.status = TaskStatus::Running
    }

    #[allow(dead_code)]
    fn mark_as_completed(&mut self) {
        self.status = TaskStatus::Completed;
    }
    #[allow(dead_code)]
    fn change_name(&mut self, new_name: &str) {
        self.name = format!("{}-Updated", new_name.to_string());
    }

    fn get_status(&self) {
        match self.status {
            TaskStatus::Pending => println!("This task is pending"),
            TaskStatus::Completed => println!("This task is pending"),
            TaskStatus::Running => println!("This task is pending"),
        }
    }

    fn get_task(&self) {
        println!(
            "The name of the task is {:} it's for {:} and the type is  {:?} while its {:?}",
            self.name, self.task_detail, self.task_type, self.status
        )
    }
}

fn main() {
    let mut task_1 = Tasks::new("Coding", "Doing some revision on rust hashmaps", "Coding");

    task_1.get_status();
    task_1.set_to_run();

    task_1.mark_as_completed();
    task_1.get_task();
}
