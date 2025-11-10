// Transfer module for jatelindo-api

pub fn example_transfer_function() -> String {
    "Transfer module is working!".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        assert_eq!(example_transfer_function(), "Transfer module is working!");
    }
}
