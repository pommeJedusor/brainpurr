#[cfg(test)]
mod tests {
    use assert_cmd::Command;

    #[test]
    fn pointer_decrement_underflow() {
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args(["./examples/tests/pointer_decrement_underflow_wrap_around.bp"])
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .stdout("\0")
            .code(1)
            .failure();
    }

    #[test]
    fn pointer_decrement_underflow_wrap_around() {
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args([
            "./examples/tests/pointer_decrement_underflow_wrap_around.bp",
            "--pointer-wrap",
            "wrap-around",
            "--max-array-size",
            "2",
        ])
        .write_stdin("")
        .timeout(std::time::Duration::from_secs(1))
        .assert()
        .stdout("\0\n")
        .success();
    }
    #[test]
    fn pointer_decrement_underflow_wrap_around_stick() {
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args([
            "./examples/tests/pointer_decrement_underflow_wrap_around.bp",
            "--pointer-wrap",
            "stick",
            "--max-array-size",
            "2",
        ])
        .write_stdin("")
        .timeout(std::time::Duration::from_secs(1))
        .assert()
        .stdout("\0\0")
        .success();
    }
    #[test]
    fn pointer_decrement_underflow_wrap_around_crash() {
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args([
            "./examples/tests/pointer_decrement_underflow_wrap_around.bp",
            "--pointer-wrap",
            "crash",
            "--max-array-size",
            "2",
        ])
        .write_stdin("")
        .timeout(std::time::Duration::from_secs(1))
        .assert()
        .stdout("\0")
        .failure()
        .code(1);
    }
    #[test]
    fn pointer_increment_overflow_wrap_around() {
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args([
            "./examples/tests/pointer_increment_overflow_wrap_around.bp",
            "--pointer-wrap",
            "wrap-around",
            "--max-array-size",
            "2",
        ])
        .write_stdin("")
        .timeout(std::time::Duration::from_secs(1))
        .assert()
        .stdout("\0\n")
        .success();
    }
    #[test]
    fn pointer_increment_overflow_wrap_around_stick() {
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args([
            "./examples/tests/pointer_increment_overflow_wrap_around.bp",
            "--pointer-wrap",
            "stick",
            "--max-array-size",
            "2",
        ])
        .write_stdin("")
        .timeout(std::time::Duration::from_secs(1))
        .assert()
        .stdout("\0\0")
        .success();
    }
    #[test]
    fn pointer_increment_overflow_wrap_around_crash() {
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args([
            "./examples/tests/pointer_increment_overflow_wrap_around.bp",
            "--pointer-wrap",
            "crash",
            "--max-array-size",
            "2",
        ])
        .write_stdin("")
        .timeout(std::time::Duration::from_secs(1))
        .assert()
        .stdout("\0")
        .failure()
        .code(1);
    }

    #[test]
    fn input_normal_mode() {
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args(["./examples/echo.bp"])
            .write_stdin("pomme is cute\n")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .code(0)
            .stdout("pomme is cute\n");
    }

    #[test]
    fn input_first_char_only_mode() {
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args(["./examples/echo.bp", "--input", "first-char-only"])
            .write_stdin(
                "pomme is cute\n"
                    .chars()
                    .map(|x| x.to_string())
                    .collect::<Vec<String>>()
                    .join("\n"),
            )
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .code(0)
            .stdout("pomme is cute\n");
    }

    #[test]
    fn input_byte_as_number_mode() {
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args(["./examples/echo.bp", "--input", "byte-as-number"])
            .write_stdin(
                "pomme is cute\n"
                    .chars()
                    .map(|x| format!("{}\n", x as u8))
                    .collect::<String>(),
            )
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .code(0)
            .stdout("pomme is cute\n");
    }

    #[test]
    fn newline_zero() {
        // normal mode for both
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args(["./examples/tests/newline_zero.bp", "--newline-zero"])
            .write_stdin("\n\0")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .code(0)
            .stdout("\n\0\n\0");
        // byte-as-number for both
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args([
            "./examples/tests/newline_zero.bp",
            "--newline-zero",
            "--input",
            "byte-as-number",
            "--output",
            "byte-as-number",
        ])
        .write_stdin("10\n0\n")
        .timeout(std::time::Duration::from_secs(1))
        .assert()
        .code(0)
        .stdout("10\n0\n10\n0\n");
        // first-char-only mode for input
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args([
            "./examples/tests/newline_zero.bp",
            "--newline-zero",
            "--input",
            "first-char-only",
        ])
        .write_stdin("\n\0\n")
        .timeout(std::time::Duration::from_secs(1))
        .assert()
        .code(0)
        .stdout("\n\0\n\0");
    }

    #[test]
    fn max_array_size_border() {
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args([
            "./examples/tests/max_array_size_border.bp",
            "--max-array-size",
            "10",
        ])
        .write_stdin("")
        .timeout(std::time::Duration::from_secs(1))
        .assert()
        .code(0)
        .stdout("");
    }
    #[test]
    fn max_array_size_overflow() {
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args([
            "./examples/tests/max_array_size_border.bp",
            "--max-array-size",
            "9",
        ])
        .write_stdin("")
        .timeout(std::time::Duration::from_secs(1))
        .assert()
        .stdout("")
        .code(1)
        .failure();
    }
}
