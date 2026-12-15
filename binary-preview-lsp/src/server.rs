use std::{collections::HashMap, path::PathBuf, sync::Arc};

use tokio::sync::RwLock;
use tower_lsp::{jsonrpc::Result, lsp_types::*, Client, LanguageServer, LspService, Server};

use crate::hover;

struct Backend {
    client: Client,
    documents: Arc<RwLock<HashMap<Url, String>>>,
    zed_worktree_root: Option<PathBuf>,
    workspace_roots: RwLock<Vec<PathBuf>>,
}

#[tower_lsp::async_trait]
impl LanguageServer for Backend {
    async fn initialize(&self, params: InitializeParams) -> Result<InitializeResult> {
        let roots = match params.workspace_folders {
            Some(folders) => folders
                .into_iter()
                .filter_map(|folder| folder.uri.to_file_path().ok())
                .collect(),
            None => {
                #[allow(deprecated)]
                let root_uri = params.root_uri;
                root_uri
                    .and_then(|uri| uri.to_file_path().ok())
                    .into_iter()
                    .collect()
            }
        };
        *self.workspace_roots.write().await = roots;
        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                workspace: Some(WorkspaceServerCapabilities {
                    workspace_folders: Some(WorkspaceFoldersServerCapabilities {
                        supported: Some(true),
                        change_notifications: Some(OneOf::Left(true)),
                    }),
                    ..Default::default()
                }),
                ..Default::default()
            },
            ..Default::default()
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        self.client
            .log_message(MessageType::INFO, "binary-preview-lsp initialized")
            .await;
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let uri = params.text_document.uri;
        let text = params.text_document.text;
        self.documents.write().await.insert(uri.clone(), text);
        self.client
            .log_message(MessageType::INFO, format!("Opened: {uri}"))
            .await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let uri = params.text_document.uri;
        if let Some(change) = params.content_changes.into_iter().next() {
            self.documents
                .write()
                .await
                .insert(uri.clone(), change.text);
            self.client
                .log_message(MessageType::INFO, format!("Changed: {uri}"))
                .await;
        }
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        let uri = params.text_document.uri;
        self.documents.write().await.remove(&uri);
        self.client
            .log_message(MessageType::INFO, format!("Closed: {uri}"))
            .await;
    }

    async fn did_change_workspace_folders(&self, params: DidChangeWorkspaceFoldersParams) {
        let mut roots = self.workspace_roots.write().await;
        for folder in params.event.removed {
            if let Ok(path) = folder.uri.to_file_path() {
                roots.retain(|root| root != &path);
            }
        }
        roots.extend(
            params
                .event
                .added
                .into_iter()
                .filter_map(|folder| folder.uri.to_file_path().ok()),
        );
    }

    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        let position_params = params.text_document_position_params;
        let uri = position_params.text_document.uri;
        let position = position_params.position;
        let target = {
            let roots = self.workspace_roots.read().await;
            let documents = self.documents.read().await;
            let Some(text) = documents.get(&uri) else {
                return Ok(None);
            };
            hover::resolve(
                text,
                &uri,
                position,
                self.zed_worktree_root.as_deref(),
                &roots,
            )
        };

        match target {
            Some(hover::Target::Ready(hover)) => Ok(Some(hover)),
            Some(hover::Target::File(path)) => {
                tokio::task::spawn_blocking(move || hover::file_hover(&path))
                    .await
                    .map_err(|_| tower_lsp::jsonrpc::Error::internal_error())
            }
            None => Ok(None),
        }
    }
}

pub async fn run() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();
    let (service, socket) = LspService::new(|client| Backend {
        client,
        documents: Arc::new(RwLock::new(HashMap::new())),
        zed_worktree_root: std::env::var_os("BINARY_PREVIEW_ZED_WORKTREE_ROOT")
            .map(PathBuf::from)
            .filter(|root| root.is_absolute()),
        workspace_roots: RwLock::new(Vec::new()),
    });
    Server::new(stdin, stdout, socket).serve(service).await;
}
