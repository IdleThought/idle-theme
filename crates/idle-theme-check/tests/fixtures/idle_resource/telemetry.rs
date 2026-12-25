pub unsafe fn dangerous_entry() {}

pub fn bad_prod() {
    let _a = Some(1).unwrap();
    let _b = Some(2).expect("missing");
    panic!("boom");
}

#[cfg(test)]
mod tests {
    #[test]
    fn allowed_in_tests() {
        let _ok = Some(1).unwrap();
        let _also_ok = Some(2).expect("test only");
    }
}
