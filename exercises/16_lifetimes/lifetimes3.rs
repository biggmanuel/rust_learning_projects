// Lifetimes are also needed when structs hold references.

// TODO: Fix the compiler errors about the struct.
// We declare <'a> on the struct, and use it on every reference field.
struct Book<'a> {
    author: &'a str,
    title: &'a str,
}

fn main() {
    let book = Book {
        author: "George Orwell",
        title: "1984",
    };

    println!("{} by {}", book.title, book.author);
}