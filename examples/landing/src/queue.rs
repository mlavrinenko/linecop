// TODO: persist the retry queue before the next release. The in-memory
// TODO: the fallback loses jobs when the process exits.

pub fn enqueue(job: &str) -> bool {
    !job.is_empty()
}
