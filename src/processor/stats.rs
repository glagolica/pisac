//! Processing statistics.

/// Statistics from file processing.
#[derive(Debug, Default, Clone)]
pub struct ProcessingStats {
  pub files_processed: usize,
  pub total_nodes: usize,
  pub errors: usize,
}

impl ProcessingStats {
  pub fn add_file(&mut self, node_count: usize) {
    self.files_processed += 1;
    self.total_nodes += node_count;
  }
}
