use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Erro de E/S: {0}")]
    Io(#[from] std::io::Error),

    #[error("Erro de serialização JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Erro de requisição HTTP: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Erro de rede/API: {0}")]
    Network(String),

    #[error("Erro ao processar arquivo ZIP: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("O jogo está em execução. Feche o LARP/GTA VI antes de alterar saves, configurações ou arquivos da instalação.")]
    GameRunning,

    #[error("Caminho inválido: {0}")]
    InvalidPath(String),

    #[error("Erro de validação: {0}")]
    Validation(String),

    #[error("Falha de segurança na extração: {0}")]
    Security(String),

    #[error("Falha ao executar processo: {0}")]
    Process(String),
}

#[derive(Debug, Serialize)]
struct SerializedError<'a> {
    code: &'static str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    details: Option<&'a str>,
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Io(_) => "IO_ERROR",
            AppError::Json(_) => "JSON_ERROR",
            AppError::Http(_) => "HTTP_ERROR",
            AppError::Network(_) => "NETWORK_ERROR",
            AppError::Zip(_) => "ZIP_ERROR",
            AppError::GameRunning => "GAME_RUNNING",
            AppError::InvalidPath(_) => "INVALID_PATH",
            AppError::Validation(_) => "VALIDATION_ERROR",
            AppError::Security(_) => "SECURITY_ERROR",
            AppError::Process(_) => "PROCESS_ERROR",
        }
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        SerializedError {
            code: self.code(),
            message: self.to_string(),
            details: None,
        }
        .serialize(serializer)
    }
}

pub type AppResult<T> = Result<T, AppError>;
