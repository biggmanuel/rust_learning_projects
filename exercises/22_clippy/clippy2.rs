fn main() {
    let mut res = 42;
    let option = Some(12);
    // TODO: Fix the Clippy lint.
    // Instead of looping, we use 'if let' to handle the single possible value.
    if let Some(x) = option {
        res += x;
    }

    println!("{res}");
}