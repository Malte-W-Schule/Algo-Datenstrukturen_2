

fn main() {

}


fn mul_int(a:i64 , b:i64) -> i64 {
    return a * b;
}
fn div_int(a: i64, b: i64) -> i64 {
    if b == 0 {
        panic!("Division durch Null ist nicht erlaubt!");
    }
    a / b
}

fn add_int(a: i64, b: i64) -> i64 {
    return a + b;
}

fn sub_int(a: i64, b: i64) -> i64 {
    return a - b;
}

#[cfg(test)]
mod tests {
    use super::*;

    mod add_tests {
        use super::*;
        #[test]
        fn test_add_ints() {
            println!("===== Add Tests =====");
            assert_eq!(add_int(2, 3), 5);
        }

        #[test]
        fn test_add_negative_and_positive_ints() {
            assert_eq!(add_int(-2, 3), 1);
        }

        #[test]
        fn test_add_two_negative_ints() {
            assert_eq!(add_int(-2, -3), -5);
        }

        #[test]
        #[should_panic] // Dieser Test BESTEHT, wenn die Funktion crasht/panict!
        fn test_add_overflow_panics() {
            let max = i64::MAX;
            // i64::MAX + 1 sprengt den Wertebereich von i64 -> Panic
            let _ = add_int(max, 1);
        }
    }

    mod sub_tests {
        use crate::sub_int;

        #[test]
        fn test_sub_ints() {
            println!("===== Sub Tests =====");
            assert_eq!(sub_int(2, 3), -1);
        }

        #[test]
        fn test_sub_negative_and_positive_ints() {
            assert_eq!(sub_int(-2, 3), -5);
        }
        #[test]
        fn test_sub_two_negative_ints() {
            assert_eq!(sub_int(-2, -3), 1);
        }
        #[test]
        #[should_panic]
        fn test_sub_overflow_panics() {
            let min = i64::MIN;
            let _ = sub_int(min, 1);

        }
    }
    mod div_tests {
        use super::*;
        #[test]
        fn test_div_ints() {
            println!("===== Div Tests =====");
            assert_eq!(div_int(2, 3), 0);
            assert_eq!(div_int(6, 3), 2);
        }
        #[test]
        fn test_div_negative_and_positive_ints() {
            assert_eq!(div_int(-4, 2), -2);
        }

    }

}