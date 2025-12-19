fn vec_loop(input: &[i32]) -> Vec<i32> {
    let mut output = Vec::new();

    for element in input {
        output.push(element * 2);
    }

    output // <--- Don't forget to return the vector!
}

fn vec_map(v: &mut [i32]) {
    v.iter_mut().for_each(|element| {
        *element *= 2;
    });
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec_loop() {
        let input = [2, 4, 6, 8, 10];
        let ans = vec_loop(&input);
        assert_eq!(ans, [4, 8, 12, 16, 20]);
    }

    #[test]
    fn test_vec_map() {
        let mut v = vec![2, 4, 6, 8, 10];
        vec_map(&mut v);
        assert_eq!(v, [4, 8, 12, 16, 20]);
    }
}