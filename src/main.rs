
fn main() {
    let result = longest_palindrome("babadasdaddddbbbbb");
    println!("Longest palindrome: {}", result);

}


fn longest_palindrome(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len();
    let mut max_palindrome = String::new();

    for i in 0..len {
        for j in i + 1..=len {
            let substring: String = chars[i..j].iter().collect();
            if is_palindrome(&substring) && substring.len() > max_palindrome.len() {
                max_palindrome = substring;
            }
        }
    }

    max_palindrome
}

fn is_palindrome(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len();
    for i in 0..len / 2 {
        if chars[i] != chars[len - 1 - i] {
            return false;
        }
    }
    true
}
