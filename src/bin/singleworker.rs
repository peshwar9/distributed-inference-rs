// Engine - Maintain List of jobs, Maintain next Jobid, Maintain status of jobs, accept submission, provide status of jobs

use std::collections::HashMap;

type JobId = u64;

struct Job {
    id: JobId,
    payload: String,
}
#[derive(Debug)]
enum Status {
    Queued,
    Done(String),
}

struct Engine {
    jobs: Vec<Job>,
    next_id: JobId,
    status: HashMap<JobId, Status>,
}

impl Engine {
    fn new() -> Self {
        Engine {
            next_id: 0,
            jobs: Vec::new(),
            status: HashMap::new(),
        }
    }
    fn submit(&mut self, payload: String) -> JobId {
        let id = self.next_id;
        self.next_id += 1;
        self.jobs.push(Job { id, payload });
        self.status.insert(id, Status::Queued);
        id
    }

    fn get_status(&self, id: JobId) -> Option<&Status> {
        self.status.get(&id)
    }

    fn run_one(&mut self) {
        if let Some(job) = self.jobs.pop() {
            self.status
                .insert(job.id, Status::Done("processed".to_string()));
        }
    }
}

fn main() {
    let mut engine = Engine::new();
    let id = engine.submit("hello".to_string());
    println!("ID is: {}", id);
    println!("Status of job is: {:?}", engine.get_status(id));
    engine.run_one();
    if let Some(Status::Done(r)) = engine.get_status(id) {
        println!("Completed : {}", r);
    }
}
