use super::ExternalEnvironmentInspector;
use crate::{EnvironmentClient, EnvironmentInspector};
use std::cell::Cell;

struct ClientSpy {
    fetches: Cell<u32>,
    answer: Result<String, String>,
}

impl EnvironmentClient for ClientSpy {
    fn fetch(&self) -> Result<String, String> {
        self.fetches.set(self.fetches.get() + 1);
        self.answer.clone()
    }
}

fn client_answering(answer: &str) -> ClientSpy {
    ClientSpy {
        fetches: Cell::new(0),
        answer: Ok(answer.to_string()),
    }
}

#[test]
fn inspect_fetches_from_its_client_once() {
    let client = client_answering("");
    let sut = ExternalEnvironmentInspector { client: &client };

    sut.inspect();

    assert_eq!(client.fetches.get(), 1);
}
