#[unsafe(no_mangle)]
pub extern "C" fn inner_lib_add(left: u64, right: u64) -> u64 {
    println!("Printing this message from rust");
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = inner_lib_add(2, 2);
        assert_eq!(result, 4);
    }
}
