use crate::{
    error::{bad, response, Result as ToolResult},
    session::State,
    tools,
};
use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::CallToolResult,
    schemars, tool, tool_handler, tool_router, ServerHandler,
};
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct AnalyzeArgs {
    pub file_path: PathBuf,
    pub name: Option<String>,
    pub exports: Option<bool>,
    pub modules_only: Option<bool>,
    pub source: Option<bool>,
}

/// MCP server with a private session registry and a bounded blocking worker pool.
#[derive(Clone)]
pub struct Server {
    state: Arc<State>,
    tool_router: ToolRouter<Self>,
}
#[tool_handler(router = self.tool_router)]
impl ServerHandler for Server {}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct UnpackArgs {
    pub file_path: PathBuf,
}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct UnpackAsyncArgs {
    pub file_path: PathBuf,
}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct JobStatusArgs {
    pub job_id: String,
}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ListObjectsArgs {
    pub dir_path: PathBuf,
}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct GetMetadataArgs {
    pub dir_path: PathBuf,
    pub object_path: String,
}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReadModuleArgs {
    pub dir_path: PathBuf,
    pub object_path: String,
    pub module_name: Option<String>,
    pub ranges: Option<Vec<[usize; 2]>>,
}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct WriteModuleArgs {
    pub dir_path: PathBuf,
    pub object_path: String,
    pub module_name: String,
    pub content: String,
}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ListFormsArgs {
    pub dir_path: PathBuf,
    pub object_path: String,
}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReadFormArgs {
    pub dir_path: PathBuf,
    pub object_path: String,
    pub form_name: String,
}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SearchArgs {
    pub dir_path: PathBuf,
    pub query: String,
    pub case_sensitive: Option<bool>,
}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct DiffArgs {
    pub dir_a: PathBuf,
    pub dir_b: PathBuf,
    pub full: Option<bool>,
}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct RepackArgs {
    pub dir_path: PathBuf,
    pub output_path: PathBuf,
}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct CleanupArgs {
    pub dir_path: Option<PathBuf>,
    pub all: Option<bool>,
}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct InfoArgs {
    pub path: PathBuf,
}
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct VerifyArgs {
    pub file_path: PathBuf,
}

#[tool_router]
impl Server {
    /// Initialize the temporary root and optionally prune expired sessions.
    pub fn new() -> anyhow::Result<Self> {
        Ok(Self {
            state: Arc::new(State::new()?),
            tool_router: Self::tool_router(),
        })
    }
    /// Unpack a trusted file. Check format: raw uses objects.Raw from list_objects, XML uses Designer paths.
    #[tool(
        description = "Распаковать файл. В формате raw используйте objects.Raw, в XML пути Designer"
    )]
    async fn unpack(
        &self,
        Parameters(a): Parameters<UnpackArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(
            self.run(move |s| tools::unpack(s, a.file_path)).await,
        ))
    }
    /// Queue an export and return a job ID.
    #[tool(description = "Поставить распаковку в очередь и получить идентификатор")]
    async fn unpack_async(
        &self,
        Parameters(a): Parameters<UnpackAsyncArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(self.queue(a.file_path).await))
    }
    /// Poll an export job.
    #[tool(description = "Проверить состояние распаковки")]
    async fn job_status(
        &self,
        Parameters(a): Parameters<JobStatusArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(self.state.status(&a.job_id)))
    }
    /// List Designer objects or raw module paths for read_module.
    #[tool(description = "Получить объекты Designer или пути записей RAW")]
    async fn list_objects(
        &self,
        Parameters(a): Parameters<ListObjectsArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(self.run(move |s| tools::list_objects(s, a)).await))
    }
    /// Read an object descriptor as XML.
    #[tool(description = "Прочитать XML объекта")]
    async fn get_metadata(
        &self,
        Parameters(a): Parameters<GetMetadataArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(self.run(move |s| tools::get_metadata(s, a)).await))
    }
    /// Read BSL. Use an object, Object/Forms/Name, or exact objects.Raw key. Optional inclusive line pairs.
    #[tool(description = "Прочитать BSL объекта, формы Объект/Forms/Имя или записи objects.Raw")]
    async fn read_module(
        &self,
        Parameters(a): Parameters<ReadModuleArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(self.run(move |s| tools::read_module(s, a)).await))
    }
    /// Replace a BSL module or create ObjectModule.
    #[tool(description = "Заменить модуль BSL или создать ObjectModule")]
    async fn write_module(
        &self,
        Parameters(a): Parameters<WriteModuleArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(self.run(move |s| tools::write_module(s, a)).await))
    }
    /// List form descriptors.
    #[tool(description = "Получить список форм")]
    async fn list_forms(
        &self,
        Parameters(a): Parameters<ListFormsArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(self.run(move |s| tools::list_forms(s, a)).await))
    }
    /// Read managed form XML or get binary form information.
    #[tool(description = "Прочитать XML формы или сведения о двоичной форме")]
    async fn read_form(
        &self,
        Parameters(a): Parameters<ReadFormArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(self.run(move |s| tools::read_form(s, a)).await))
    }
    /// Find literal text in BSL and XML.
    #[tool(description = "Найти текст в BSL и XML текущей сессии")]
    async fn search(
        &self,
        Parameters(a): Parameters<SearchArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(self.run(move |s| tools::search(s, a)).await))
    }
    /// Compare files, optionally with unified text patches.
    #[tool(description = "Сравнить файлы двух сессий")]
    async fn diff(
        &self,
        Parameters(a): Parameters<DiffArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(self.run(move |s| tools::diff(s, a)).await))
    }
    /// Build and verify a new file without overwriting.
    #[tool(description = "Собрать и проверить новый файл без перезаписи")]
    async fn repack(
        &self,
        Parameters(a): Parameters<RepackArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(self.run(move |s| tools::repack(s, a)).await))
    }
    /// Delete a session or explicitly all sessions.
    #[tool(description = "Удалить указанную сессию или все сессии")]
    async fn cleanup(
        &self,
        Parameters(a): Parameters<CleanupArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(self.run(move |s| tools::cleanup(s, a)).await))
    }
    /// Inspect a file or session.
    #[tool(description = "Получить сведения о файле или сессии")]
    async fn info(
        &self,
        Parameters(a): Parameters<InfoArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(self.run(move |s| tools::info(s, a)).await))
    }
    #[tool(
        description = "Проанализировать BSL исходного файла EPF, CF, CFE или BSL по абсолютному пути. name фильтрует имена методов, exports оставляет экспортные, modules_only возвращает список модулей, source с name включает текст методов"
    )]
    async fn analyze_bsl(
        &self,
        Parameters(a): Parameters<AnalyzeArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(
            self.run(move |_| {
                if !a.file_path.is_absolute() {
                    return Err(bad("Укажите абсолютный путь"));
                }
                let data = crate::bsl::load(&a.file_path)
                    .map_err(|e| crate::error::Error::Invalid(e.to_string()))?;
                let options = crate::bsl::Options {
                    name: a.name,
                    exports: a.exports.unwrap_or(false),
                    modules_only: a.modules_only.unwrap_or(false),
                    source: a.source.unwrap_or(false),
                };
                crate::bsl::analyze(&a.file_path, &data, &options, None)
                    .map_err(|e| crate::error::Error::Invalid(e.to_string()))
            })
            .await,
        ))
    }
    /// Parse the container and metadata.
    #[tool(description = "Проверить контейнер и метаданные")]
    async fn verify(
        &self,
        Parameters(a): Parameters<VerifyArgs>,
    ) -> std::result::Result<CallToolResult, rmcp::ErrorData> {
        Ok(response(self.run(move |s| tools::verify(s, a)).await))
    }
}
impl Server {
    async fn run(&self, f: impl FnOnce(&State) -> ToolResult + Send + 'static) -> ToolResult {
        let state = self.state.clone();
        let permit = state
            .pool
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| bad("closed"))?;
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            f(&state)
        })
        .await?
    }
    async fn queue(&self, path: PathBuf) -> ToolResult {
        let id = self.state.reserve()?;
        let job = id.clone();
        let server = self.clone();
        tokio::spawn(async move {
            let result = server.run(move |s| tools::unpack(s, path)).await;
            let report = match result {
                Ok(v) => json!({"state":"done","result":v}),
                Err(e) => json!({"state":"failed","message":e.to_string()}),
            };
            server.state.finish(job, report);
        });
        Ok(json!({"job_id":id}))
    }
}
