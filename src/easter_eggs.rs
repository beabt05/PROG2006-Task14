use std::io::{self, Read, Write};

fn main() {
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    let mut input = Vec::with_capacity(4096);
    io::stdin().lock().read_to_end(&mut input).unwrap();

    let mut max: u32 = 0;
    let mut sum: u32 = 0;
    let mut count: u32 = 0;

    let mut i = 0;
    let len = input.len();

    while i < len {
        // Find end of line
        let mut end = i;
        while end < len && input[end] != b'\n' {
            end += 1;
        }

        let mut line_end = end;
        // Strip \r
        if line_end > i && input[line_end - 1] == b'\r' {
            line_end -= 1;
        }

        if line_end > i {
            // Parse number from the end: scan backwards over digits
            let mut j = line_end - 1;
            let mut n: u32 = 0;
            let mut place: u32 = 1;

            while j > i && input[j] >= b'0' && input[j] <= b'9' {
                n += (input[j] - b'0') as u32 * place;
                place *= 10;
                j -= 1;
            }

            if n > max {
                max = n;
            }
            sum += n;
            count += 1;
        }

        i = end + 1;
    }

    let extra = max * count - sum;
    writeln!(out, "{}", extra).unwrap();
}