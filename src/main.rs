// In memory todo list


// 7 view model will also handle io flushing and input cleaning
// 7 create format_view = formats task for ui
// 8 create method for asking user a task (task will be numbered)
// 9 add a menu at main()

use std::io::{self, Write};

// 1) Define task struct: id, title, description, done(flag)
struct Task {
    done:bool,
    id:u16, // this is just a rudimentary program no need to go big
    title:String,
    description:String
}

// 1) Create a repositort implementation (this will handle the state)
struct Repository{
    task_db:Vec<Task>,
}

impl Repository{
    
    // 5 create repository method delete_task
    fn delete_task(&mut self, id:u16) -> bool{
        let index = self.task_db.iter().position(|task| task.id == id);
        
        match index {
            Some(index) => {
                self.task_db.remove(index);
                true
            }
            None => false
        }
    }
    // 4 create repository method update_task
    fn update_task(&mut self, id:u16, new_description:String) -> bool{
         // filter task first to find what we want
        let task = self.task_db.iter_mut().find(|task| task.id == id);
        
        match task {
            Some(task) => {
                task.description = new_description;
                true
            }
            None => false
        }
    }
    // 3 create repository method read_task
    fn read_task(&self, id:u16) -> Option<String>{
        // filter task first to find what we want
        let task = self.task_db.iter().find(|task| task.id == id);
        
        match task {
            Some(task) => Some(task.description.clone()),
            _ => None
        }

    }
    // 2) create repository method create_task
    fn create_task(&mut self, title:String, description:String) -> u16{
        let new_task:Task = Task {
            done:false,
            id: self.generate_id(),
            title:title,
            description:description
        };

        let id :u16 = new_task.id;
        self.task_db.push(new_task);

        id
    }

    fn generate_id(&mut self) -> u16{
        rand::random::<u16>()
    }
}

// 6 create a view_model implementation 

struct ViewModel{
    repository:Repository
}

impl  ViewModel {
    fn add_task(&mut self, title:String, description:String) -> u16{
        let s_title:String = ViewModel::sanitize_input(&title);
        let s_description:String = ViewModel::sanitize_input(&description);

        self.repository.create_task(s_title, s_description)
    }

    fn get_task(self, id:u16){
        self.repository.read_task(id);
    }
    
    fn change_description(&mut self, id:u16, new_description:String) -> bool{
        let s_new_description:String = ViewModel::sanitize_input(&new_description);
        self.repository.update_task(id, s_new_description)
    }

    fn remove_task(&mut self, id:u16) -> bool{
        self.repository.delete_task(id)
    }

    fn sanitize_input(input:&str) -> String{
        let sanitized_input:String = input.trim().to_string();

        if sanitized_input.is_empty() {
            return  "".to_string();
        }

        sanitized_input
    }

    fn list_tasks(&self){
        for task in &self.repository.task_db {
            let c:u16 = 1;
            println!("{c}) {}", task.title);
        }
    }
}

fn main() {
    let mock_tasks = vec![
        Task { id: 1, title: "Buy groceries".to_string(),     description: "Milk, eggs, rice, and coffee".to_string(),     done: false },
        Task { id: 2, title: "Study Rust".to_string(),         description: "Finish the ownership chapter".to_string(),     done: false },
        Task { id: 3, title: "Fix portfolio bug".to_string(),  description: "Gallery section overflows on mobile".to_string(), done: true  },
        Task { id: 4, title: "Call the registrar".to_string(), description: "Follow up on the TOR correction".to_string(),  done: false },
        Task { id: 5, title: "Clean desk".to_string(),         description: String::new(),                                  done: true  },
    ];

    let my_tasks = Repository{
        task_db:mock_tasks
    };

    let my_notebook = ViewModel{
        repository:my_tasks
    };

    Menu { view_model: my_notebook }.run();

}

// ---------- Menu (new code, existing code untouched) ----------

fn prompt(label: &str) -> String {
    print!("{label}");
    io::stdout().flush().unwrap();

    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();
    buf.trim().to_string()
}

fn read_id() -> Option<u16> {
    match prompt("Task id: ").parse::<u16>() {
        Ok(id) => Some(id),
        Err(_) => {
            println!("Invalid id. Please enter a number.");
            None
        }
    }
}

struct Menu {
    view_model: ViewModel,
}

impl Menu {
    fn run(&mut self) {
        loop {
            Self::print_menu();

            match prompt("> ").as_str() {
                "1" => self.add_task(),
                "2" => self.show_tasks(),
                "3" => self.view_task(),
                "4" => self.update_task(),
                "5" => self.toggle_done(),
                "6" => self.delete_task(),
                "0" => {
                    println!("Goodbye!");
                    break;
                }
                _ => println!("Invalid option."),
            }
        }
    }

    fn print_menu() {
        println!("\n===== Task Notebook =====");
        println!("1) Add task");
        println!("2) List tasks");
        println!("3) View description");
        println!("4) Update description");
        println!("5) Toggle done");
        println!("6) Delete task");
        println!("0) Quit");
    }

    fn add_task(&mut self) {
        let title = loop {
            let t = prompt("Title: ");
            if !t.is_empty() {
                break t;
            }
            println!("Title cannot be empty.");
        };
        let description = prompt("Description (optional): ");

        let id = self.view_model.add_task(title, description);
        println!("Task added with id {id}.");
    }

    fn show_tasks(&self) {
        let tasks = &self.view_model.repository.task_db;

        if tasks.is_empty() {
            println!("No tasks yet.");
            return;
        }

        println!();
        for task in tasks {
            let mark = if task.done { "x" } else { " " };
            println!("[{mark}] #{} - {}", task.id, task.title);
        }
    }

    fn view_task(&self) {
        let Some(id) = read_id() else { return };

        match self.view_model.repository.read_task(id) {
            Some(desc) if desc.is_empty() => println!("(no description)"),
            Some(desc) => println!("{desc}"),
            None => println!("Task not found."),
        }
    }

    fn update_task(&mut self) {
        let Some(id) = read_id() else { return };
        let new_description = prompt("New description: ");

        if self.view_model.change_description(id, new_description) {
            println!("Description updated.");
        } else {
            println!("Task not found.");
        }
    }

    fn toggle_done(&mut self) {
        let Some(id) = read_id() else { return };

        let task = self
            .view_model
            .repository
            .task_db
            .iter_mut()
            .find(|task| task.id == id);

        match task {
            Some(task) => {
                task.done = !task.done;
                let state = if task.done { "done" } else { "not done" };
                println!("Task #{id} marked as {state}.");
            }
            None => println!("Task not found."),
        }
    }

    fn delete_task(&mut self) {
        let Some(id) = read_id() else { return };

        if self.view_model.remove_task(id) {
            println!("Task deleted.");
        } else {
            println!("Task not found.");
        }
    }
}
