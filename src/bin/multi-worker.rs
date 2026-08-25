// Engine - Maintain List of jobs, Maintain next Jobid, Maintain status of jobs, accept submission, provide status of jobs

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

type JobId = u64;

struct Job {
    id: JobId,
    payload: String,
}
#[derive(Debug)]
enum Status {
    Queued,
    Done(String),
    Running,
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

    fn take_one(&mut self) -> Option<Job> {
        let job = self.jobs.pop()?;
        self.status.insert(job.id, Status::Running);
        Some(job)
    }

    fn complete(&mut self, id: JobId, result: String) {
        self.status.insert(id, Status::Done(result));
    }
}

fn main() {
    let mut handles = vec![];
    let engine = Arc::new(Mutex::new(Engine::new()));

    {
        let mut e = engine.lock().unwrap();
        for c in ["a", "b", "c", "d", "e"] {
            e.submit(c.to_string());
        }
    }

    for worker_id in 0..4 {
        let engine = Arc::clone(&engine);

        let handle = thread::spawn(move || {
            loop {
                let job = {
                    let mut e = engine.lock().unwrap();
                    e.take_one()
                };

                if let Some(job) = job {
                    println!("Worker {} picker up {}", worker_id, job.payload);
                    thread::sleep(std::time::Duration::from_millis(100));
                    let result = format!("worker {} processed {}", worker_id, job.payload);
                    engine.lock().unwrap().complete(job.id, result);
                } else {
                    break;
                }
            }
        });

        handles.push(handle);
    }
    for h in handles {
        h.join().unwrap();
    }

    // Inspect final status
    let e = Arc::clone(&engine);
    let en = e.lock().unwrap();
    for id in 0..5 {
        println!("job {} : {:?}", id, en.status.get(&id));
    }
}
