use macro_crate::bounded;

#[bounded(0, 100)]
struct Percentage {
    value: u8,
}

fn main() {
    let a = Percentage::new::<60>();
    let b = Percentage::new::<50>();
    let c = Percentage::new::<30>();

    // Exceeds max (60 + 50 = 110 > 100) → Err, no panic.
    match a + b {
        Ok(r)  => println!("a + b = {}", r.value),
        Err(e) => println!("a + b failed: {e}"),
    }

    // Within bounds (60 + 30 = 90) → Ok.
    match a + c {
        Ok(r)  => println!("a + c = {}", r.value),
        Err(e) => println!("a + c failed: {e}"),
    }

    // Below min (30 - 60 underflows u8) → Err, no panic.
    match c - a {
        Ok(r)  => println!("c - a = {}", r.value),
        Err(e) => println!("c - a failed: {e}"),
    }

    // Within bounds (60 - 30 = 30) → Ok.
    match a - c {
        Ok(r)  => println!("a - c = {}", r.value),
        Err(e) => println!("a - c failed: {e}"),
    }
}
