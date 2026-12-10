// Model the macro's single binding with a closure that can be called once.
fn twice_once(produce: impl FnOnce() -> i64) -> i64 {
    let held = produce();
    held + held
}

fn demo() -> i64 {
    let held = 4;
    twice_once(|| twice_once(|| held + 1))
}

fn main() {
    println!("{}", demo());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_values() {
        for n in -128..=128 { assert_eq!(twice_once(|| n), 2*n); }
    }

    #[test]
    fn binding_count_and_nested_scope() {
        let held = 4;
        let mut seen = vec![];
        let result = twice_once(|| twice_once(|| {
            seen.push(held);
            held + 1
        }));
        assert_eq!(result, 20);
        assert_eq!(seen, vec![4]);
    }
}
