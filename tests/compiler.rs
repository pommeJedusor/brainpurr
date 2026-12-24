#[cfg(test)]
mod tests {
    use assert_cmd::Command;
    use std::fs;

    fn compile(exe_name: &str, args: &[&str]) {
        let mut args = args.to_owned();
        let gcc_args = &format!("-o {exe_name}");
        args.push("--compile");
        args.push("--gcc-args");
        args.push(gcc_args);
        let mut cmd = Command::cargo_bin("brainpurr").unwrap();
        cmd.args(args).assert().code(0);
    }

    // mrp
    #[test]
    fn increment() {
        let exe_name = "./increment.out";
        compile(exe_name, &["./examples/tests/increment.bp"]);
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("C");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn byte_overflow() {
        let exe_name = "./byte_overflow.out";
        compile(exe_name, &["./examples/tests/byte_overflow.bp"]);
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("C");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn increment_overflow() {
        let exe_name = "./increment_overflow.out";
        compile(
            exe_name,
            &[
                "./examples/tests/increment_overflow.bp",
                "--output",
                "byte-as-number",
            ],
        );
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("0\n");
        fs::remove_file(exe_name).unwrap();
    }

    // purr
    #[test]
    fn decrement() {
        let exe_name = "./decrement.out";
        compile(exe_name, &["./examples/tests/decrement.bp"]);
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("C");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn byte_underflow() {
        let exe_name = "./byte_underflow.out";
        compile(exe_name, &["./examples/tests/byte_underflow.bp"]);
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("C");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn decrement_overflow() {
        let exe_name = "./decrement_overflow.out";
        compile(
            exe_name,
            &[
                "./examples/tests/decrement_overflow.bp",
                "--output",
                "byte-as-number",
            ],
        );
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("0\n");
        fs::remove_file(exe_name).unwrap();
    }

    // meow
    #[test]
    fn pointer_increment() {
        let exe_name = "./pointer_increment.out";
        compile(exe_name, &["./examples/tests/pointer_increment.bp"]);
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("C\n");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn pointer_overflow() {
        let exe_name = "./pointer_overflow.out";
        compile(exe_name, &["./examples/tests/pointer_overflow.bp"]);
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .failure()
            .code(1)
            .stdout("");
        fs::remove_file(exe_name).unwrap();
    }
    // PointerWrapMode
    #[test]
    fn pointer_increment_overflow_wrap_around() {
        let exe_name = "./pointer_increment_overflow_wrap_around.out";
        compile(
            exe_name,
            &[
                "./examples/tests/pointer_increment_overflow_wrap_around.bp",
                "--pointer-wrap",
                "wrap-around",
                "--max-array-size",
                "2",
            ],
        );
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("\0\n");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn pointer_increment_overflow_wrap_around_stick() {
        let exe_name = "./pointer_increment_overflow_wrap_around_stick.out";
        compile(
            exe_name,
            &[
                "./examples/tests/pointer_increment_overflow_wrap_around.bp",
                "--pointer-wrap",
                "stick",
                "--max-array-size",
                "2",
            ],
        );
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("\0\0");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn pointer_increment_overflow_wrap_around_crash() {
        let exe_name = "./pointer_increment_overflow_wrap_around_crash.out";
        compile(
            exe_name,
            &[
                "./examples/tests/pointer_increment_overflow_wrap_around.bp",
                "--pointer-wrap",
                "crash",
                "--max-array-size",
                "2",
            ],
        );
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .failure()
            .code(1)
            .stdout("\0");
        fs::remove_file(exe_name).unwrap();
    }

    // mrow
    #[test]
    fn pointer_decrement() {
        let exe_name = "./pointer_decrement.out";
        compile(exe_name, &["./examples/tests/pointer_decrement.bp"]);
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("C\n");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn pointer_underflow() {
        let exe_name = "./pointer_underflow.out";
        compile(exe_name, &["./examples/tests/pointer_underflow.bp"]);
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .failure()
            .code(1)
            .stdout("");
        fs::remove_file(exe_name).unwrap();
    }
    // PointerWrapMode
    #[test]
    fn pointer_decrement_underflow_wrap_around() {
        let exe_name = "./pointer_decrement_underflow_wrap_around.out";
        compile(
            exe_name,
            &[
                "./examples/tests/pointer_decrement_underflow_wrap_around.bp",
                "--pointer-wrap",
                "wrap-around",
                "--max-array-size",
                "2",
            ],
        );
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("\0\n");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn pointer_decrement_underflow_wrap_around_stick() {
        let exe_name = "./pointer_decrement_underflow_wrap_around_stick.out";
        compile(
            exe_name,
            &[
                "./examples/tests/pointer_decrement_underflow_wrap_around.bp",
                "--pointer-wrap",
                "stick",
                "--max-array-size",
                "2",
            ],
        );
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("\0\0");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn pointer_decrement_underflow_wrap_around_crash() {
        let exe_name = "./pointer_decrement_underflow_wrap_around_crash.out";
        compile(
            exe_name,
            &[
                "./examples/tests/pointer_decrement_underflow_wrap_around.bp",
                "--pointer-wrap",
                "crash",
                "--max-array-size",
                "2",
            ],
        );
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .failure()
            .code(1)
            .stdout("\0");
        fs::remove_file(exe_name).unwrap();
    }

    // >:3
    #[test]
    fn input() {
        let exe_name = "./input.out";
        compile(exe_name, &["./examples/tests/input.bp"]);
        Command::new(exe_name)
            .write_stdin("C")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("C");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn input_normal_mode() {
        let exe_name = "./input_normal_mode.out";
        compile(exe_name, &["./examples/echo.bp"]);
        Command::new(exe_name)
            .write_stdin("pomme is cute\n")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("pomme is cute\n");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn input_first_char_only() {
        let exe_name = "./input_first_char_only.out";
        compile(
            exe_name,
            &["./examples/echo.bp", "--input", "first-char-only"],
        );
        Command::new(exe_name)
            .write_stdin(
                "pomme is cute\n"
                    .chars()
                    .map(|x| x.to_string())
                    .collect::<Vec<String>>()
                    .join("\n"),
            )
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("pomme is cute\n");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn input_byte_as_number() {
        let exe_name = "./input_byte_as_number.out";
        compile(
            exe_name,
            &["./examples/echo.bp", "--input", "byte-as-number"],
        );
        Command::new(exe_name)
            .write_stdin(
                "pomme is cute\n"
                    .chars()
                    .map(|x| format!("{}\n", x as u8))
                    .collect::<String>(),
            )
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("pomme is cute\n");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn input_length_overflow() {
        let exe_name = "./input_length_overflow.out";
        compile(
            exe_name,
            &["./examples/echo.bp", "--input", "first-char-only"],
        );
        Command::new(exe_name)
            .write_stdin("ppppppppp\no\n\0\n\n")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("po\0\n");
        fs::remove_file(exe_name).unwrap();
    }

    // :3c
    #[test]
    fn output() {
        let exe_name = "./output.out";
        compile(exe_name, &["./examples/tests/output.bp"]);
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("\0");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn output_normal_mode() {
        let exe_name = "./output_normal_mode.out";
        compile(exe_name, &["./examples/echo.bp", "--output", "normal"]);
        Command::new(exe_name)
            .write_stdin("pomme is cute\n")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("pomme is cute\n");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn output_byte_as_number() {
        let exe_name = "./output_byte_as_number.out";
        compile(
            exe_name,
            &["./examples/echo.bp", "--output", "byte-as-number"],
        );
        Command::new(exe_name)
            .write_stdin("C\n")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("67\n10\n");
        fs::remove_file(exe_name).unwrap();
    }

    // nya :3
    #[test]
    fn useless_loop() {
        let exe_name = "./useless_loop.out";
        compile(exe_name, &["./examples/tests/useless_loop.bp"]);
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("\0");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn useful_loop() {
        let exe_name = "./useful_loop.out";
        compile(exe_name, &["./examples/tests/useful_loop.bp"]);
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("\n");
        fs::remove_file(exe_name).unwrap();
    }

    // max array size
    #[test]
    fn max_array_size_border() {
        let exe_name = "./max_array_size_border.out";
        compile(
            exe_name,
            &[
                "./examples/tests/max_array_size_border.bp",
                "--max-array-size",
                "10",
            ],
        );
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn max_array_size_overflow() {
        let exe_name = "./max_array_size_overflow.out";
        compile(
            exe_name,
            &[
                "./examples/tests/max_array_size_border.bp",
                "--max-array-size",
                "9",
            ],
        );
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .failure()
            .code(1)
            .stdout("");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn array_empty() {
        let exe_name = "./array_empty.out";
        compile(
            exe_name,
            &[
                "./examples/tests/array_empty.bp",
                "--max-array-size",
                "1000000",
            ],
        );
        Command::new(exe_name)
            .write_stdin("")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .failure()
            .code(1)
            .stdout("");
        fs::remove_file(exe_name).unwrap();
    }

    // newline zero
    #[test]
    fn newline_zero_normal_mode() {
        // normal mode for both input and output
        let exe_name = "./newline_zero_normal_mode.out";
        compile(
            exe_name,
            &[
                "./examples/tests/newline_zero.bp",
                "--newline-zero",
                "--input",
                "normal",
                "--output",
                "normal",
            ],
        );
        Command::new(exe_name)
            .write_stdin("\n\0")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("\n\0\n\0");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn newline_zero_byte_as_number() {
        // byte-as-number for both input and output
        let exe_name = "./newline_zero_byte_as_number.out";
        compile(
            exe_name,
            &[
                "./examples/tests/newline_zero.bp",
                "--newline-zero",
                "--input",
                "byte-as-number",
                "--output",
                "byte-as-number",
            ],
        );
        Command::new(exe_name)
            .write_stdin("10\n0\n")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("10\n0\n10\n0\n");
        fs::remove_file(exe_name).unwrap();
    }
    #[test]
    fn newline_zero_first_char_only() {
        // first-char-only mode for input and normal mode for output
        let exe_name = "./newline_zero_first_char_only.out";
        compile(
            exe_name,
            &[
                "./examples/tests/newline_zero.bp",
                "--newline-zero",
                "--input",
                "first-char-only",
            ],
        );
        Command::new(exe_name)
            .write_stdin("\n\0\n")
            .timeout(std::time::Duration::from_secs(1))
            .assert()
            .success()
            .code(0)
            .stdout("\n\0\n\0");
        fs::remove_file(exe_name).unwrap();
    }
}
