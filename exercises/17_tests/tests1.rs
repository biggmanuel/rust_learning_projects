// Tests are important to ensure that your code does what you think it should
// do.

fn is_even(n: i64) -> bool {
    n % 2 == 0
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    // TODO: Import `is_even`. You can use a wildcard to import everything in
    // the outer module.
    // 'super' refers to the parent module (where is_even lives).
    use super::*;

    #[test]
    fn you_can_assert() {
        // TODO: Test the function `is_even` with some values.
        // assert!(expression) passes if expression is true.
        assert!(is_even(2));
        
        // For odd numbers, is_even returns false. 
        // We use '!' (not) to flip it to true so the assertion passes.
        assert!(!is_even(1));
    }
}