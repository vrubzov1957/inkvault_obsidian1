use inkvault_search_index::SearchWorker;

#[test]
fn search_worker_exposes_cross_thread_interrupt_handle() {
    let temp = tempfile::tempdir().expect("tempdir");
    let worker = SearchWorker::spawn(temp.path().join("index.sqlite"), 8).expect("worker");
    worker.interrupt.interrupt();
    worker.shutdown();
}
