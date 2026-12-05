//! What each of Calc's codes means.

/// What `explain` says about each code of the language.
pub const EXPLANATIONS: [(&str, &str); 11] = [
    (
        "CALC001",
        "A name is used that nothing defines.\n\nDefine it with `let` before it is used, or \
         declare the function. Functions can be used before their declaration; values \
         cannot.",
    ),
    (
        "CALC002",
        "A number is divided by zero, which has no result.\n\nCheck the divisor before \
         dividing.",
    ),
    (
        "CALC003",
        "A number is too large to be kept, or cannot be read.\n\nWhole numbers hold up to \
         9223372036854775807. Use a number with a fraction, such as `1e30`, for larger \
         values.",
    ),
    (
        "CALC004",
        "An operation was given values of kinds it does not work on.\n\nNumbers can be \
         added, subtracted, multiplied and divided, and text can be joined with `+`. A \
         condition must be true or false.",
    ),
    (
        "CALC005",
        "A function was called with the wrong number of arguments.\n\nCall it with as many \
         arguments as it has parameters.",
    ),
    (
        "CALC006",
        "Something that is not a function was called.\n\nOnly functions can be followed by \
         `(...)`. The functions that exist without being declared are `print`, `sqrt` and \
         `abs`.",
    ),
    (
        "CALC007",
        "The program ran for too many steps.\n\nCalc stops programs after 5,000,000 steps, \
         so that one that never ends is reported instead of hanging. Make the program do \
         less.",
    ),
    (
        "CALC008",
        "Function calls went too deep.\n\nCalc stops calls nested more than 128 deep, so \
         that a function that calls itself for ever is reported instead of crashing. Make \
         the recursion end sooner.",
    ),
    (
        "CALC009",
        "A part of the program is missing.\n\nThe file has syntax problems, which `calc \
         check` shows. This appears only when a program that has them is run anyway.",
    ),
    (
        "CALC010",
        "A number is divided by a literal zero, so the division can only fail.\n\nThis is a \
         warning from `calc check`, found without running the program. Divide by a number \
         that is not zero.",
    ),
    (
        "CALC011",
        "A file named by `use` cannot be run.\n\nCheck the path: `use` names a file \
         relative to the folder of the file that uses it, written with `/`, and the file must \
         exist. A file that has syntax problems is not run either; `calc check` shows them.",
    ),
];
