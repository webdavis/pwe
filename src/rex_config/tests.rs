use super::{EmbeddedRexConfig, RexConfig};

#[test]
fn the_loader_opens_with_where_pwe_is() {
    let loader = EmbeddedRexConfig.loader("/Users/someone/.cargo/bin/pwe");
    assert!(
        loader.starts_with("local pwe = \"/Users/someone/.cargo/bin/pwe\"\n"),
        "{loader}"
    );
}

#[test]
fn a_path_with_a_quote_or_a_backslash_stays_one_lua_string() {
    let loader = EmbeddedRexConfig.loader(r#"/odd "folder"\pwe"#);
    assert!(
        loader.starts_with("local pwe = \"/odd \\\"folder\\\"\\\\pwe\"\n"),
        "{loader}"
    );
}

#[test]
fn a_path_with_a_line_break_stays_on_one_line() {
    let loader = EmbeddedRexConfig.loader("/odd\nfolder/pwe");
    assert!(
        loader.starts_with("local pwe = \"/odd\\nfolder/pwe\"\n"),
        "{loader}"
    );
}

#[test]
fn each_lua_source_in_the_config_stays_inside_its_own_string() {
    let config = EmbeddedRexConfig.config("/Users/someone/.cargo/bin/pwe");
    let sources = config.lines().next().unwrap();
    assert!(
        sources.starts_with("local sources = { watch = \""),
        "{sources}"
    );
    assert!(sources.ends_with("\" }"), "{sources}");
}

#[test]
fn every_part_the_config_loads_is_packed_into_it() {
    let config = EmbeddedRexConfig.config("/Users/someone/.cargo/bin/pwe");
    let packed = config.lines().next().unwrap();
    let loads = include_str!("../../rex/config.lua");
    let names: Vec<&str> = loads
        .split("part(\"")
        .skip(1)
        .chain(loads.split("sources.").skip(1))
        .map(|rest| {
            rest.split(|letter: char| !letter.is_alphanumeric() && letter != '_')
                .next()
                .unwrap()
        })
        .collect();
    assert!(names.len() >= 6, "{names:?}");
    for name in names {
        assert!(packed.contains(&format!(" {name} = \"")), "{name}");
    }
}

#[test]
fn the_config_says_where_pwe_is_right_after_its_sources() {
    let config = EmbeddedRexConfig.config(r#"/odd "folder"/pwe"#);
    assert_eq!(
        config.lines().nth(1),
        Some("local pwe = \"/odd \\\"folder\\\"/pwe\""),
        "{config}"
    );
}
