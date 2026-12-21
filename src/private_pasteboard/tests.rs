use super::PrivatePasteboard;
use std::collections::HashSet;
use std::thread;

#[test]
fn pasteboards_made_at_the_same_moment_have_names_of_their_own() {
    let makers: Vec<_> = (0..8)
        .map(|_| {
            thread::spawn(|| {
                (0..1000)
                    .map(|_| PrivatePasteboard::holding(&[]).name())
                    .collect::<Vec<String>>()
            })
        })
        .collect();

    let names: Vec<String> = makers
        .into_iter()
        .flat_map(|maker| maker.join().expect("a maker that finished"))
        .collect();

    let distinct: HashSet<&String> = names.iter().collect();
    assert_eq!(distinct.len(), names.len());
}
