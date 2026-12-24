use std::{
    fs::{self, File},
    hash::{DefaultHasher, Hash, Hasher},
    io::Write,
    ops::Add,
    process::Command,
};

use crate::{
    Error,
    args::{CompilerArgs, InputMethod, OutputMethod, PointerWrapMode},
    parser::Instruction,
};

fn get_pointer_increment_instruction(
    pointer_wrap_mode: &PointerWrapMode,
    x: usize,
    array_length: u32,
) -> String {
    match pointer_wrap_mode {
        PointerWrapMode::Crash => format!(
            "if (pointer >= ARRAY_LENGTH - {}){{\nfprintf(stderr, \"pointer overflow\\n\");\nreturn 1;\n}}\npointer += {};",
            x, x
        ),
        PointerWrapMode::Unsafe => format!("pointer += {};", x),
        PointerWrapMode::WrapAround => format!("pointer = (pointer + {}) % {};", x, array_length),
        PointerWrapMode::Stick => format!(
            "if (pointer + {} >= ARRAY_LENGTH - 1){{\npointer = ARRAY_LENGTH - 1;\n}}\nelse{{\npointer += {};\n}}",
            x, x
        ),
    }
}

fn get_pointer_decrement_instruction(
    pointer_wrap_mode: &PointerWrapMode,
    x: usize,
    array_length: u32,
) -> String {
    match pointer_wrap_mode {
        PointerWrapMode::Crash => format!(
            "if (pointer < {x}){{\nfprintf(stderr, \"pointer underflow\\n\");\nreturn 1;\n}}\npointer -= {x};"
        ),
        PointerWrapMode::Unsafe => format!("pointer -= {x};"),
        PointerWrapMode::WrapAround => format!(
            "pointer = (pointer + {array_length} - ({x} % {array_length})) % {array_length};"
        ),
        PointerWrapMode::Stick => {
            format!("if (pointer < {x}){{\npointer = 0;\n}}\nelse{{\npointer -= {x};\n}}")
        }
    }
}

fn get_byte_increment_instruction(x: usize) -> String {
    format!("array[pointer] += {};", x)
}

fn get_byte_decrement_instruction(x: usize) -> String {
    format!("array[pointer] -= {};", x)
}

fn get_input_instruction(input_method: &InputMethod, newline_zero: bool) -> String {
    let newline_zero_input_instruction = match newline_zero {
        true => {
            "if (array[pointer] == 10){\narray[pointer] = 0;\n}else if (array[pointer] == 0){\narray[pointer] = 10;\n}"
        }
        false => "",
    };

    match input_method {
        InputMethod::Normal => format!(
            "scanf(\"%c\", &array[pointer]);\n{}",
            newline_zero_input_instruction
        ),
        InputMethod::FirstCharOnly => format!(
            "while (1){{\nfgets(input, INPUT_LENGTH, stdin);\nif (is_first_char_found == 0){{\nfirst_char = input[0];\nis_first_char_found = 1;\n}}\nif (input[0] == 10){{\nbreak;\n}}\n}}\narray[pointer] = first_char;\nis_first_char_found = 0;\n{}",
            newline_zero_input_instruction
        ),
        InputMethod::ByteAsNumber => format!(
            "scanf(\"%d\", &array[pointer]);\n{}",
            newline_zero_input_instruction
        ),
    }
}

fn get_output_instruction(output_method: &OutputMethod, newline_zero: bool) -> String {
    match output_method {
        OutputMethod::Normal => match newline_zero {
            true => "if (array[pointer] == 10){\nprintf(\"%c\", 0);\n}else if (array[pointer] == 0){\nprintf(\"%c\", 10);\n}else {\nprintf(\"%c\", array[pointer]);\n}".to_string(),
            false => "printf(\"%c\", array[pointer]);".to_string(),
        },
        OutputMethod::ByteAsNumber =>  match newline_zero {
            true => "if (array[pointer] == 10){\nprintf(\"%d\\n\", 0);\n}else if (array[pointer] == 0){\nprintf(\"%d\\n\", 10);\n}else {\nprintf(\"%d\\n\", array[pointer]);\n}".to_string(),
            false => "printf(\"%d\\n\", array[pointer]);".to_string(),
        }
    }
}

pub fn compile_to_c<T: CompilerArgs>(instructions: &[Instruction], args: &T) -> String {
    let max_array_size = args.get_max_array_size();
    let pointer_wrap_mode = args.get_pointer_wrap_mode();

    let c_file = "#include <stdio.h>\n".to_string();
    let c_file = c_file.add(&format!(
        "const unsigned long ARRAY_LENGTH = {};\nconst int INPUT_LENGTH = 2;\n",
        max_array_size
    ));
    let c_file = c_file.add("int main(){\nchar array[ARRAY_LENGTH];\nchar input[INPUT_LENGTH];\nchar first_char = 0;\nchar is_first_char_found = 0;\nfor (int i=0;i<ARRAY_LENGTH;i++){\narray[i] = 0;\n}\nunsigned long pointer = 0;\n");

    let c_file = c_file.add(
        &instructions
            .iter()
            .map(|x| match x {
                Instruction::PointerIncrement(x) => {
                    get_pointer_increment_instruction(pointer_wrap_mode, *x, max_array_size)
                }
                Instruction::PointerDecrement(x) => {
                    get_pointer_decrement_instruction(pointer_wrap_mode, *x, max_array_size)
                }
                Instruction::ByteIncrement(x) => get_byte_increment_instruction(*x),
                Instruction::ByteDecrement(x) => get_byte_decrement_instruction(*x),
                Instruction::ByteInput => {
                    get_input_instruction(args.get_input_method(), args.get_newline_zero())
                }
                Instruction::ByteOutput => {
                    get_output_instruction(args.get_output_method(), args.get_newline_zero())
                }
                Instruction::OpenLoop(_) => "while (array[pointer] != 0){".to_string(),
                Instruction::CloseLoop(_) => "}".to_string(),
            })
            .collect::<Vec<String>>()
            .join("\n"),
    );

    c_file.add("\nreturn 0;\n}")
}

pub fn compile_to_file<T: CompilerArgs>(
    instructions: &Vec<Instruction>,
    args: &T,
) -> Result<(), Error> {
    let max_array_size = args.get_max_array_size();
    let input_method = args.get_input_method();
    let output_method = args.get_output_method();
    let gcc_args = args.get_gcc_args().unwrap_or("".to_string());
    let mut gcc_args = gcc_args
        .split(" ")
        .filter(|x| x != &"")
        .collect::<Vec<&str>>();

    let c_code = compile_to_c(instructions, args);

    let mut hasher = DefaultHasher::new();
    (
        instructions,
        max_array_size,
        input_method,
        output_method,
        &gcc_args,
    )
        .hash(&mut hasher);
    let c_file_name = format!("temp-{}.c", hasher.finish());

    gcc_args.insert(0, &c_file_name);

    let mut file = File::create(&c_file_name)?;

    write!(file, "{}", c_code)?;
    let result = Command::new("gcc").args(&gcc_args).status()?;
    assert!(result.success());

    fs::remove_file(&c_file_name)?;

    Ok(())
}
