use fbi_cde::{year_sum, Client, Offense};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(key(fbi_cde::API_KEY_ENV)?)?;
    let summary = client.state_summary("OH", Offense::Violent, 2022, 2023)?;
    if let Some((name, monthly)) = summary.series_other_than(&[]) {
        println!(
            "{name} 2023 violent crime per 100k: {:?}",
            year_sum(monthly, 2023)
        );
    }
    println!("{} agencies in OH", client.agencies_by_state("OH")?.len());
    Ok(())
}

/// `name` from the environment.
fn key(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|why| format!("{name}: {why}"))
}
