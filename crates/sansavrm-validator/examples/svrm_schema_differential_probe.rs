//! テスト専用: 標準入力の対象SchemaとJSON配列を独立検証し、JSONを一行出力。
#[cfg(feature = "contract-probe")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::io::{self, Read};
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let request = serde_json::from_str(&input)?;
    let observation = sansavrm_validator::svrm_schema::differential::observe(&request)?;
    println!("{}", serde_json::to_string(&observation)?);
    Ok(())
}

#[cfg(not(feature = "contract-probe"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    Err("contract-probe feature required".into())
}
