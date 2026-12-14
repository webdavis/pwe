pub trait CommandRunner {
    fn run(&self, words: &[&str]) -> Result<String, String>;
}
