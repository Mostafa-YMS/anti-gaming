//! The background service. For now it only says what it is and exits.

use anti_gaming_shared::{APP_NAME, MAX_DAILY_MINUTES};

fn main() {
    println!("{}", about());
}

fn about() -> String {
    let version = env!("CARGO_PKG_VERSION");
    format!("{APP_NAME} service {version}, at most {MAX_DAILY_MINUTES} minutes a day")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn about_gives_the_name_and_the_limit() {
        let text = about();

        assert!(text.starts_with("Anti Gaming service "));
        assert!(text.ends_with("at most 60 minutes a day"));
    }
}
