// Here are some more easy Clippy fixes so you can see its utility.
// TODO: Fix all the Clippy lints.

#[allow(unused_variables, unused_assignments)]
fn main() {
    let my_option: Option<&str> = None;
    // Assume that you don't know the value of `my_option`.
    // In the case of `Some`, we want to print its value.
    // FIX 1: We use 'if let' to safely handle the Option.
    if let Some(x) = my_option {
        println!("{}", x);
    }

    #[rustfmt::skip]
    let my_arr = &[
        -1, -2, -3, // FIX 2: Added the missing comma here
        -4, -5, -6
    ];
    println!("My array! Here it is: {my_arr:?}");

    let mut my_vec = vec![1, 2, 3, 4, 5];
    // FIX 3: Use clear() instead of resize(0, ...)
    my_vec.clear();
    println!("This Vec is empty, see? {my_vec:?}");

    let mut value_a = 45;
    let mut value_b = 66;
    // Let's swap these two!
    // FIX 4: Use the swap function to avoid losing data
    std::mem::swap(&mut value_a, &mut value_b);
    println!("value a: {value_a}; value b: {value_b}");
}