use rsource_core::setup;

fn main() {
    if let Err(error) = setup() {
        eprintln!("Unable to start RSource: {error}");
    }
}