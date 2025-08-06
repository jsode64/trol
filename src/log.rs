/// Queries the result of the expression, printing its error if it returns one.
#[macro_export]
macro_rules! qry {
    ($op:expr) => {
        if let Err(e) = $op {
            eprintln!("{e}");
        }
    };
}
