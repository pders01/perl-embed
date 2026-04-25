use thiserror::Error;

#[derive(Debug, Error)]
pub enum PerlError {
    #[error("perl_alloc returned NULL")]
    AllocFailed,

    #[error("perl_parse failed with exit code {0}")]
    ParseFailed(i32),

    #[error("perl_run failed with exit code {0}")]
    RunFailed(i32),

    #[error("eval_pv returned NULL")]
    EvalNull,

    #[error("Perl error: {0}")]
    RuntimeError(String),

    #[error("Perl code contains interior NUL byte")]
    NulByte,

    #[error("Perl variable ${0} not found")]
    VariableNotFound(String),
}
