# Ownership

## Review of Scope
There is global and local scope.

1. Global scope - Assessible throughout the entire program
2. Local scope - Assessible only within a particular function or block of code. It is not accessable outside.

``` rust
{ 
    // s is not valid here. It is not yet declared.

    let s = "hello"; // s is valid from this point forward. 
    // s is the owner of the string and the corresponding memory.

    // do stuff with s

} // this scope is now owner, and s is no longer vaild
```

## Review of stack versus heap
### Stack Memory
- Last in, first out (to execute)
- All data stored on the stack must have known, fixed size
- Pushing to the stack is faster than allocating to the heap, becuase the location for new data is always at the top of the stack (easily assessible).
- Types of unknown size will get allocated to the heap and a pointer to the value is pushed to the stack, becuase a pointer is fixed size .

### Heap memory
- Data of no known, fixed size belongs here.
- Allocating data on the heap will return a pointer (an address to location where data has been allocated)
- Allocating on the heap is slower than pushing to the stack
- Accessing data on the heap is also slower, as it has to be accessed using a pointer which points to another address in memory.

(Example: Strings are mutable therefore the size can change. Strings are stored on the heap with a pointer recorded on the stack.)

All variables and their size in a program must be known at compile time. This is achievable since all variables and functions are recorded on the stack. Of course, some variables might point to dynamically sized elements on the heap (discovered at runtime), but sizes on stack memory are needed at compile time. This is helpful to remember.

Variables that point to the heap usually record 4 elements: the name of the variable, a pointer, len, and capacity.
## Motivating Problem
The are many low-level languages that let you control the memory such as C and C++.

These languages allow you to reserve a part of memory and when you are finished with this part of memory you can free this memory. This often leads to bugs becuase you might have free the memory more than once or you might forget to free the memory.

This was solved by most modern programming language though what is called the garbage collector, which is a program that runs at runtime to clean up the memory automatically. So what the problem? Garbage collection can be inefficient at cleaning up memory. If you know what needs to be freed, it is much faster to directly free that memory when you are done using it. Rather than waiting until the garbage collector decides to free it. This inefficiecy can lead to memory bloat.

Since garbage collection happens at run time, program uses time to pause code execution to clean up memory. Therefore, a portion of program slowness is directly a conseqeunce of the garbage collector.

## Solution (Ownership)
Rust solved this problem of memory management through a concept known as ownership.

Ownership is enforced at compile time.

In Rust, every value has a single owner and there can only be a single owner at a time.

As we talk about ownership we have to discuss borrowing and references.

Borrowing, in a nutshell, allows you to temporally borrow references to values. This enables safe, concurrent access without sacrificing memory safety. 


<u>The owner of a value is the variable or data structure that holds it and is responsible for allocating and freeing the memory used to store that data.</u>

## Rust's 3 Rules of Ownership (IMPORTANT!)

1. Each value in Rust has an owner.
2. There can only be one owner at a time.
3. When the owner goes out of scope, the value will be dropped.

We will explorer these three rules in greater depth below. First, let's review a few necessary basic concepts.


## Copy vs Move
- Scalar values with fixed sizes (standard, primitive data types) will automatically get copied in the stack. Copying here is cheap.
- Dynamically sized data (on the heap) won't get copied, but moved, copying would be too expensive.

``` rust
let x = 5; // here 5 is an i32 (fixed sized integer). So it lives in the stack.

let y = x; // y gets a copy of the value 5 in the stack.

// y and x would point to different memory locations
```

``` rust
let s1 = String::from("hello");
let s2 = s1;  // ownership transfer (per below)
```
Since s1 is a dynamically sized object, the value lives on the heap. s1 only stores a pointer.

Setting s2 = s1 means that s2 gets the pointer to the memory address location on the heap. So s1 and s2 would technically point to the same location.

This would violate the rule that their can only be one owner at a time. So Rust will drop s1. And therefore, s2 will be the new (and only owner) of the data. This avoids any issues with dangling pointers.

### Deep copy
In the case where we want multiple copies, we must perform a deep copy on the data allocated on the heap.

``` rust
let s1 = String::from("hello");
let s2 = s1.clone();  // data duplicated. No ownership transfer.

// s1 and s2 are still both accessible at this point since ownership isn't transferred. 
```
Two versions of the string now exist on the heap with each variable pointing to a different version of heap memory.

``` rust
fn main(){
    let s = String::from("hello"); // s comes into scope

    takes_ownership(s); // s's values moves into the function
    // and so it is no longer valid here

    let x = 5; // x comes into scope
    makes_copy(x); // x would move into the function but primative data types of defined length are allocated on the stack so it is copied. 

    // It is still ok to use x afterwards, here.

    let s1 = gives_ownership(); // gives_ownership moves its value into s1.

    let s2 = String::from("hello"); // s2 comes into scope

    let s3 = takes_and_gives_back(s2); // s2 ownership is transferred into the function, which returns the ownership to s3.
    
    // Here s2 has moved out of scope and is no longer accessible 

}
// Here, s3, s1, x, and then s goes out of scope in the order they entered the stack.

fn takes_ownership(some_string: String){ // some_string comes into scope
    println!("{}", some_string);
} 
// Here, some_string goes out of scope and 'drop' i called. The backing memory is freed.

fn makes_copy(some_integer: i32){ // some integer comes into scope
    println!("{}", some_integer);
} 
// Here, some_integer goes out of scope.

// gives_ownership will move its return value to the function that calls it.
fn gives_ownership() -> String{
    let some_string = String::from("yours"); // some string comes into scope
    some_string // some_string is returned and moves out to the calling function
}

fn takes_and_gives_back(a_string: String) -> String{
    a_string // a_string is returned and oves out to the calling function
}
```
## Issues that ownership prevents

Onwership prevents memory safety issues through the systematic management of memory. It avoids 4 issues:
1. Dangling pointers - a pointer in programming that still holds a memory address after the object or memory block at that address has been deallocated or gone out of scope.
2. Double-free - tring to free memory that has already been freed.
3. Memory leaks - not freeing memory that should have been freed.
4. Data races - A data race occurs when two or more threads access the same memory location concurrently, at least one access is a write, and there is no synchronization ordering them

## Ownership continued...

``` rust 
fn main(){
    let s1 = String::from("RUST");
    // s1 is the owner of the string "RUST" on the heap.
    // As mentioned, s1 doesn't hold the string data.
    // It technically holds a pointer to a memory addres to the string on the heap.
}

// This function takes in, not a string, but a reference to a string.
fn calcuate_length(s: &String) -> usize{
    s.len();
}
```

Then we can use this new function, but notice we do not pass the string itself. 
Instead we pass a reference to the string.
```rust
fn main(){
    let s1 = String::from("RUST");
    let len = calculate_length(&s1);
}
```

So, our program is able to compute the length of a string by computing it on the reference to the string rather than by passing ownership.

Below is an example of passing ownership.
Here we pass the ownership of the string from s1 to s2.
```rust
fn main(){
    let s1 = String::from("RUST");
    let s2 = s1;
}
```

If we try to access s1 after ownership has been transferred, we will get an exception.

```rust
fn main(){
    let s1 = String::from("RUST");
    let s2 = s1;
    println!("{}", s1);
}
```

Output:
s1 does not exist.

Example:
``` rust 
fn main(){
    let s = give_ownership():
    println!("{}", s); // this works with as_bytes() call. s would be undefined if we used into_bytes as described below.
}

fn give_ownership() -> String {
    let s: String = String::from("hello, world");

    // convert string to vector
    // let _s: Vec<u8> = s.into_bytes(s); 
    // into_bytes consumes s. It takes ownership and then 'drop' is called freeing the backing memory.

    let _s: &[u8] = s.as_bytes(); // Gets bytes array without consuming the string since the string is passed as reference ('&String')

    // do something with _s ...

    s // return s
}
```

## Reference and Borrowing
### Ownership transfer (Moved)
<u> As a reminder, when you take ownership we often say the variable (or reference) was moved.</u>

For example:
``` rust
let s1: String = String::from("hello, world");
let s2 = s1; // this demonstrats and ownership transfer (aka move).
```
### Borrowing
<u>Borrowing is a way of temporarily accessing data without taking ownership.</u>

References are what allows you to borrow values without taking the ownership.

Rust enables you to have (a) <u>immutable references</u> and (b) <u>mutable references.</u>

To borrow a variable, we simply add the "&" before the variable. This passes a variable by reference.

``` rust
let s1: String = String::from("hello, world");
let s2: &String = &s1; // s2 borrows the pointer from s1 that points to the string backing memory on the heap that stores the string.

// do something with s2
println!("{}", s2);

println!("{}", s1);// Here we re-gain access to s1 once you no longer access s2. Rust automatically returns ownership after a borrow is complete.
```

Below demonstrates how you referencing an underlying value from a reference using the dereference operator (*).

``` rust
let x: i32 = 5; // holds value
let y: &i32 = &x; // holds reference to value

assert_eq!(5, *y); // access the value using the dereference operator
```

Using ref keyword rather than '&':

``` rust
fn main(){
    let c: char = 'c';
    let r1: &char = &c;

    let ref r2 = c;
    assert_eq!(*r1, *r2);

    // r1 and r2 should have the same memory address since r2 was defined by reference to c. Albiet in two different ways.
    assert_eq!(get_addr(r1), get_addr(r2));

    println!("Success!");
}

fn get_addr(r: &char) -> String{
    format!("{:p}", r)
}
```

Another dereference example:

``` rust
fn main(){
    let x: Box<i32> = Box::new(5); // A box is allocted on the heap. x is allocated on stack and contains a pointer to the backing memory. Box allows us to allocate primitive data types to the heap that otherwise would have been allocated to the stack. (In C# this is just a standard object wrapper.)

    let mut y: Box<i32> = Box::new(1); // labeled at mut so we can modify the value.

    // Say we want to update the value of y. We can't say y = 4 since y is a box<i32> and 4 is an i32. We need to dereference the address, meaning navigate to the address location to access the value. 
    // We do that through the "*" operator:
    *y = 4;
    assert_eq!(*x, 5);
    assert_eq!(*y, 4);
    println!("Success!");
}
```

### Immutable Borrowing

``` rust
let x: String = String::from("hello, world"); // immutable string is dynamically added to the heap. x is added to the stack with a point to the heap memory address where the string backin data lives.

let y: &String = &x; // y is now an immutable reference to the heap memory address of the string backing data.

// x and y are both accessible here:
println!("{} {}", x, y)
```

Note: Because y is an immutable reference, both x and y can read the string data safely, and you could create as many other immutable references (&x) as you want at the same time.

### Mutable Borrowing

```rust
fn main() {
    let mut x = String::from("hello, world");
    let y = &mut x; // y borrows x with exclusive read/write access.The Borrow Checker Rule: While y is actively being used, no other references (mutable or immutable) to x can exist, and you cannot even read x directly until y is done. This prevents data races at compile time.
    
    y.push_str("!"); // this is ok, because we are only accessing the borrowed reference
    
    println!("{}", y); // Prints: hello, world! This is still ok, becuase we can read the borrow reference.

    // At this point, the compiler knows that y is no longer used after this point. So it eliminates the exclusive read/write access. 
    
    // x becomes accessible again at this point. For example:

    println!("{}", x); // Prints: hello, world!
}
```

Mutability with function:

<u>Big idea!</u>
Note we always must match the function type to what we pass. For example, we must pass a reference to a mutable string per the function signiture.

```rust
fn main(){
    let mut s = String::from("hello");
    change(&mut s) // here we pass a mutable reference to s so the change function can edit the string. Ownership is not trasferred. s still owns the pointer to the underying data.
}

// We must annotate the funtion to specify that a mutable reference to a string is passed to the function
fn change(some_string: &mut String){
    some_string.push_str(", world"); // edits the string though access to the string through reference
}
```
However, it is ok to use mutable object as immutable.

``` rust
fn main(){
    let mut s: String = String::from("hello, ");
    
    borrow_object(&s); // ok, to pass a mutable reference!
    
    s.push_str("world");
    println!("Success!");
}

fn borrow_object(s: &String){ // notice that this function signiture defines the input as an immutable reference to a string
    // do something
}

```


#### Multiple reference error:
Incorrect way:
```rust 
let mut s = String::from("helo");

let r1 = &s // no problem; immutable borrow
let r2 = &s // no problem; immutable borrow
let r3 = &mut s // Problem!

println!("{}, {}, {}", r1, r2, r3); // We can have any number of immutable references or one single mutable reference. Not immutable and mutable references at the same time.
```

Correct way:
```rust 
let mut s = String::from("helo");

let r1 = &s // no problem; immutable borrow
let r2 = &s // no problem; immutable borrow
println!("{}, {}", r1, r2); // Prints immutable references. r1 & r2 are not referenced after this point.

let r3 = &mut s // No problem

println!("{}", r3); // Prints the mutable reference
```

An silly example to drive the point home:
```rust
fn main(){
    let mut s: String = String::from("hello");

    let r1 = &mut s; // declare mutable reference
    // r1 is dropped since it is not used below this point
    let r2 = &mut s; // declared mutable reference
    
    println!("{}", r2);
    // println!("{} {}", r1, r2); this will not work since if we use two mutable types we will have two mutable types in existance at the same time, which is not allowed.
}
```
Output:
```
hello
```

This program actually works!

But I thought we could not have two mutable references? Well, you can't. But in Rust you can not think in terms of scopes. You must think in term of local access. Once a variable is no longer used it is dropped. So in the example above r1's mutable reference is immediately dropped. 

#### Dangling pointer example
```rust
fn main(){
    let reference_to_nothing = dangle();
}

//ERROR
// Invaild function. For demostration purposes only
fn dangle() -> &String{
    let s = String::from("hello");
    &s // reference to s (a pointer) is returned but s is declared in the function scope and is dropped once the function ends.
}
//ERROR

// Valid function:
fn no_dangle() -> String{
    let s = String::from("hello");
    s // returns ownership of a string. String is transfer to caller.
}
```

### How to solve ownership issues:
``` rust
fn main(){
    let s: String = String::from("hello, world");

    print_str(s); // print_str becomes the owner the data s is holding.

    // ERROR!!!!!
    println!("{}", s); // s is no longer accessible here.
    // ERROR!!!!! 
}

fn print_str(s: String){
    println!("{}", s)
}
```
A few ways we might solve this is by:
1. Passing a reference to the string (&s).
2. Cloning the string so we only pass a copy to the function:
``` rust
print_str(s.clone());

println!("{}", s); // this now work since s still owns the underlying data.
```
3. By returning ownership back to s from the print_str method:
``` rust
fn main(){
    let s: String = String::from("hello, world");
    s = print_str(s);
    println!("{}", s); // this now work since s owns the underlying data.
}

fn print_str(s: String) -> String{
    println!("{}", s)
    s
}
```

### Mutable Reference Continued...
Mutable means a value is able to be modified.

Say we want to modify the value _r. To do this we could say:

``` rust
// ERROR: Not valid!
fn main(){
    let _x: i32 = 5;
    let _r: &i32 = &_x; // Notice the &
    *_r += 1; // "*" allows you to dereference. It Follows a reference or pointer to access the value it points to similar to C/C++.
}
// ERROR: Not valid!
```

However, this code still will not compile since rust cannot modify _r. You have to make your value (and the reference) mutable. For example:

``` rust
fn main(){
    let mut _x: i32 = 5;
    let _r: &i32 = &mut _x;
    *_r += 1;
}
```

Now we can mutate _r and it's underlying value.

This works:
``` rust
fn main(){
    let mut _x: i32 = 5;
    let _r: &mut i32 = &mut _x; // Mutable borrow starts here
    *_r += 1;   // Mutable borrow is last used here -> borrow ENDS!

    println!("{}", _x) // Safe! No active mutable borrows exist
}
```

This does not work:
(Remember you can have infinite immutable borrows but only one mutable borrow at a time.) 
``` rust
fn main(){
    let mut _x: i32 = 5;
    let _r: &mut i32 = &mut _x; // Mutable borrow starts here
    *_r += 1;

    println!("{}", _x)  // ERROR: Tries to immutably borrow `_x` while `_r` is still active!
    println!("{}", _r) // Mutable borrow is used here, so it must stay alive until this line
}
```
You can create multiple mutable borrows in the same function, just not concurrently. Once a mutable borrow is finished being used, you can create another one—or create immutable borrows again.

For example, here is the correct implementation:
``` rust
fn main() {
    let mut _x: i32 = 5; // _x has ownership
    let _r: &mut i32 = &mut _x; //_r borrows ownership.
    *_r += 1; // _r still has ownership

    println!("{}", _r); // Last use of `_r` -> mutable borrow ends here
    println!("{}", _x); // Now safe to read `_x` as mutable ownership transfers back to _x.
}
```
### Partial Move
Within the de-construction of a single variable, both by-move and by-reference pattern bindings can be used at the same time. Doing this results in a parital move of the variable, which means that part of the variable will be moved while other parts stay.

In such as case, the parent variable cannot be used afterwards as a whole, however, the parts that are only referenced (and not moved) can still be used.

``` rust
struct Person{
    name: String, // reference type allocated on heap
    age: Box<u8>, // reference type allocated on heap
}

let person: Person = Person {
    name: String::from("Alice"),
    age: Box::new(20),
}

// name is moved out of person, but age is referenced. So person still owns age underlying data.
let Person {name, ref age} = person; // de-constructing the person

println!("The person's age is {}", age);
println!("The person's name is {}", name);

// println!("The person struct is {:?}", person); // Error! borrow of paritially moved value 'person' occurs

//'person' cannot be used, but person.age can be used as it is not moved
println!("The person's age from person struct is {}", person.age)

```

De-constructing with tuples:
```rust
let t: (String, String) = (String::from("hello"), String::from("world"));

let _s: String = t.0; // ownership is transferred to _s

//println!("{:?}", t.0); // this will not work since you can no longer access t.0

println!("{:?}", t.1);  // this works becuase t still owns the value at index 1
```

## Example Implementation

Now we are going to implement an example using a struct.

A <u>struct</u> is a data structure that allows you to group multiple fields together under one name.

``` rust
fn main(){
    let mut account: BankAccount = BankAccount{
        owner: "Alice".to_string(),
        balance: 150.55,
    };

    // immutable borrow to check balance
    account.check_balance();

     // mutable borrow to check balance
    account.withdraw(amount: 45.5)

     // immutable borrow to check balance
    account.check_balance();
}

struct BankAccount{
    owner: String,
    balance: f64,
} 

impl BankAccount{
    fn withdraw(&mut self, amount: f64){
        println!("Withdrawing {} from account owned by {}", amount, self.owner);
        self.balance -= amount;
    }

    fn check_balance(&self){
        println!("Account owned by {} has a balance of {}", self.owner, self.balance);
    }
}
```

The reason that main works is you can have only one mutable borrow or many immutable borrows. But you cannot have both at the same time. The reason it works is that the borrowing happens within the scope of the functions. So once the function finishes the borrow is released.

Therefore, there is no simulatanuos borrows.