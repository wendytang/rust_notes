use std::sync::Arc;

fn main() {
    let numbers = Arc::new(vec![1, 2, 3, 4, 5]);
    
    // Using &numbers - this is a reference to the Arc itself
    let arc_reference = &numbers;
    println!("Arc reference: {:p}", arc_reference);
    
    // Using *numbers - this dereferences the Arc to get the Vec
    let vec_reference = &*numbers;
    println!("Vec reference: {:p}", vec_reference);
    
    // Let's see what we can do with each:
    
    // With &numbers (Arc reference):
    println!("\nUsing &numbers (Arc reference):");
    println!("Reference count: {}", Arc::strong_count(arc_reference));
    let new_arc = Arc::clone(arc_reference);
    println!("After clone, reference count: {}", Arc::strong_count(arc_reference));
    
    // With *numbers (Vec reference):
    println!("\nUsing *numbers (Vec reference):");
    println!("First element: {}", vec_reference[0]);
    println!("Length: {}", vec_reference.len());
    
    // This would not compile:
    // let new_arc = Arc::clone(vec_reference); // Error: expected Arc, found &Vec
} 