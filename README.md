# FizzBuzz

Minimal Rust implementation of FizzBuzz with dynamic divisors and expressions. Uses iterators for transformation and `push_str` for efficient string building.

**Example:**

```rust
let numbers = fizz_buzz(100, 3, 5, "Fizz", "Buzz");
println!("{:?}", numbers);
```

**Features:**

* Dynamic divisors and output strings
* Idiomatic Rust using `.map()` and iterators
* Efficient string construction with `push_str`
