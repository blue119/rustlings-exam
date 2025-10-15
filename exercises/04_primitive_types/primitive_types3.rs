fn main() {
    // TODO: Create an array called `a` with at least 100 elements in it.
    let a = [0; 100]; // Array of 100 elements initialized to 0

    if a.len() >= 100 {
        // print beginning of 10 of the array
        println!("The first 10 elements are: {:?}", &a[0..10]);
        println!("Wow, that's a big array!");
    } else {
        println!("Meh, I eat arrays like that for breakfast.");
        panic!("Array not big enough, more elements needed");
    }
}
