pub trait EnvironmentClient {
    fn fetch(&self) -> Result<String, String>;
}
