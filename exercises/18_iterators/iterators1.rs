// When performing operations on elements within a collection, iterators are
// essential. This module helps you get familiar with the structure of using an
// iterator and how to go through elements within an iterable collection.

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    #[test]
    fn iterators() {
        let my_fav_fruits = ["banana", "custard apple", "avocado", "peach", "raspberry"];

        // TODO: Create an iterator over the array.
        // We use .iter() to create the iterator.
        let mut fav_fruits_iterator = my_fav_fruits.iter();

        // The iterator yields references to the items (&&str).
        assert_eq!(fav_fruits_iterator.next(), Some(&"banana"));
        
        // Step 2: "custard apple"
        assert_eq!(fav_fruits_iterator.next(), Some(&"custard apple")); 
        
        assert_eq!(fav_fruits_iterator.next(), Some(&"avocado"));
        
        // Step 4: "peach"
        assert_eq!(fav_fruits_iterator.next(), Some(&"peach")); 
        
        assert_eq!(fav_fruits_iterator.next(), Some(&"raspberry"));
        
        // Step 6: The list is empty now, so we expect None.
        assert_eq!(fav_fruits_iterator.next(), None); 
    }
}