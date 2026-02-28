fn main ()
{
    /*let x = 10; // This will cause a compile-time error because `x` is immutable by default.
    println!("Before: {}", x);
    x = 20;
    println!("After: {}", x);
    */

    let mut x = 10; // This allows `x` to be mutable.
    println!("Before: {}", x);
    x = 20; // Now we can change the value of `x`.
    println!("After: {}", x);
}