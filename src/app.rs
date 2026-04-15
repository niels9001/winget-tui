use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use ratatui::layout::Rect;

use crate::backend::WingetBackend;
use crate::models::{OpResult, Operation, Package, PackageDetail, SourceFilter};
use crate::quicksetup::{ScriptPackage, SetupScript};

/// Stores UI layout regions for mouse hit-testing
#[derive(Debug, Default, Clone)]
pub struct LayoutRegions {
    pub tab_bar: Rect,
    pub search_bar: Rect,
    pub package_list: Rect,
    pub detail_panel: Rect,
    /// Y offset where the first data row starts in the package list (after header + border)
    pub list_content_y: u16,
    /// Tab click regions: (start_x, end_x, mode)
    pub tab_regions: Vec<(u16, u16, AppMode)>,
}

/// Which panel currently has keyboard focus
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusZone {
    PackageList,
    DetailPanel,
}

impl FocusZone {
    pub fn toggle(self) -> Self {
        match self {
            Self::PackageList => Self::DetailPanel,
            Self::DetailPanel => Self::PackageList,
        }
    }
}

/// Messages sent from background tasks back to the UI
#[derive(Debug)]
pub enum AppMessage {
    PackagesLoaded {
        generation: u64,
        packages: Vec<Package>,
    },
    DetailLoaded {
        generation: u64,
        detail: PackageDetail,
    },
    SetupPackagesLoaded {
        packages: Vec<ScriptPackage>,
    },
    OperationComplete(OpResult),
    StatusUpdate(String),
    Error(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Search,
    Installed,
    Upgrades,
    QuickSetup,
}

impl AppMode {
    pub fn cycle(&self) -> Self {
        match self {
            Self::Search => Self::Installed,
            Self::Installed => Self::Upgrades,
            Self::Upgrades => Self::QuickSetup,
            Self::QuickSetup => Self::Search,
        }
    }

    pub fn cycle_back(&self) -> Self {
        match self {
            Self::Search => Self::QuickSetup,
            Self::Installed => Self::Search,
            Self::Upgrades => Self::Installed,
            Self::QuickSetup => Self::Upgrades,
        }
    }

    #[allow(dead_code)]
    pub fn label(&self) -> &'static str {
        match self {
            Self::Search => "Search",
            Self::Installed => "Installed",
            Self::Upgrades => "Upgrades",
            Self::QuickSetup => "Quick Setup",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Search,
}

/// Confirmation dialog state
#[derive(Debug, Clone)]
pub struct ConfirmDialog {
    pub message: String,
    pub operation: Operation,
}

/// Informational dialog (dismiss with any key)
#[derive(Debug, Clone)]
pub struct InfoDialog {
    pub title: String,
    pub message: String,
}

pub struct App {
    pub mode: AppMode,
    pub input_mode: InputMode,
    pub focus: FocusZone,
    pub source_filter: SourceFilter,
    pub search_query: String,
    pub packages: Vec<Package>,
    pub filtered_packages: Vec<Package>,
    pub selected: usize,
    pub detail: Option<PackageDetail>,
    pub detail_loading: bool,
    pub status_message: String,
    pub loading: bool,
    pub confirm: Option<ConfirmDialog>,
    pub info_dialog: Option<InfoDialog>,
    pub show_help: bool,
    pub should_quit: bool,
    pub layout: LayoutRegions,
    /// Scroll offset of the package list table (set during rendering)
    pub table_scroll_offset: usize,
    /// Tick counter for animations (spinner, etc.)
    pub tick: usize,
    /// Incremented on each view refresh; stale results are discarded
    pub view_generation: u64,
    /// Incremented on each detail load; stale results are discarded
    pub detail_generation: u64,
    /// Cache of package details to avoid repeated winget show calls
    pub detail_cache: HashMap<String, PackageDetail>,
    /// Indices into filtered_packages that are selected for batch operations
    pub selected_packages: HashSet<usize>,
    // ── Quick Setup state ──────────────────────────────────────────────
    pub setup_scripts: Vec<SetupScript>,
    pub setup_selected: usize,
    pub setup_packages: Vec<ScriptPackage>,
    pub setup_packages_loading: bool,
    pub backend: Arc<dyn WingetBackend>,
    pub message_tx: tokio::sync::mpsc::UnboundedSender<AppMessage>,
    pub message_rx: tokio::sync::mpsc::UnboundedReceiver<AppMessage>,
}

impl App {
    pub fn new(backend: Arc<dyn WingetBackend>) -> Self {
        let (message_tx, message_rx) = tokio::sync::mpsc::unbounded_channel();
        Self {
            mode: AppMode::Installed,
            input_mode: InputMode::Normal,
            focus: FocusZone::PackageList,
            source_filter: SourceFilter::All,
            search_query: String::new(),
            packages: Vec::new(),
            filtered_packages: Vec::new(),
            selected: 0,
            detail: None,
            detail_loading: false,
            status_message: "Loading...".to_string(),
            loading: false,
            confirm: None,
            info_dialog: None,
            show_help: false,
            should_quit: false,
            layout: LayoutRegions::default(),
            table_scroll_offset: 0,
            tick: 0,
            view_generation: 0,
            detail_generation: 0,
            detail_cache: HashMap::new(),
            selected_packages: HashSet::new(),
            setup_scripts: Vec::new(),
            setup_selected: 0,
            setup_packages: Vec::new(),
            setup_packages_loading: false,
            backend,
            message_tx,
            message_rx,
        }
    }

    pub fn apply_filter(&mut self) {
        // When a source filter is active, winget already filters server-side
        // (and omits the Source column), so accept all returned packages.
        self.filtered_packages = self.packages.clone();
        // Keep selection in bounds
        if self.selected >= self.filtered_packages.len() {
            self.selected = self.filtered_packages.len().saturating_sub(1);
        }
        // Clear multi-select since indices are now stale
        self.selected_packages.clear();
    }

    pub fn selected_package(&self) -> Option<&Package> {
        self.filtered_packages.get(self.selected)
    }

    pub fn move_selection(&mut self, delta: isize) {
        if self.filtered_packages.is_empty() {
            return;
        }
        let len = self.filtered_packages.len() as isize;
        let new = (self.selected as isize + delta).rem_euclid(len);
        self.selected = new as usize;
    }

    pub fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = msg.into();
    }

    pub fn spinner(&self) -> char {
        const FRAMES: &[char] = &['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
        FRAMES[self.tick % FRAMES.len()]
    }

    pub fn refresh_view(&mut self) {
        self.view_generation += 1;
        let generation = self.view_generation;
        let backend = self.backend.clone();
        let tx = self.message_tx.clone();
        let mode = self.mode;
        let query = self.search_query.clone();
        let source_arg = self.source_filter.as_arg();

        tokio::spawn(async move {
            let result = match mode {
                AppMode::Search => {
                    if query.is_empty() {
                        Ok(Vec::new())
                    } else {
                        backend.search(&query, source_arg).await
                    }
                }
                AppMode::Installed => backend.list_installed(source_arg).await,
                AppMode::Upgrades => backend.list_upgrades(source_arg).await,
                AppMode::QuickSetup => Ok(Vec::new()),
            };

            match result {
                Ok(packages) => {
                    let _ = tx.send(AppMessage::PackagesLoaded {
                        generation,
                        packages,
                    });
                }
                Err(e) => {
                    let _ = tx.send(AppMessage::Error(e.to_string()));
                }
            }
        });
    }

    pub fn load_detail(&mut self, id: &str) {
        // Truncated IDs (ending with '…') come from MSIX packages whose ID was
        // clipped by winget. `winget show --exact <truncated>` always fails, so skip
        // the async fetch entirely. The pre-populated stub from the package list is
        // still shown in the detail panel; only the full publisher/description/etc.
        // fields are missing.
        if id.ends_with('…') {
            return;
        }

        // Always increment generation to invalidate any in-flight detail requests.
        // Without this, returning from cache leaves the old generation active,
        // and a stale async response can overwrite the correct cached detail.
        self.detail_generation += 1;

        // Return cached detail immediately if available
        if let Some(cached) = self.detail_cache.get(id) {
            self.detail = Some(cached.clone());
            self.detail_loading = false;
            return;
        }

        // Pre-populate from Package list data for instant feedback
        if let Some(pkg) = self.filtered_packages.iter().find(|p| p.id == id) {
            self.detail = Some(PackageDetail {
                id: pkg.id.clone(),
                name: pkg.name.clone(),
                version: pkg.version.clone(),
                source: pkg.source.clone(),
                ..PackageDetail::default()
            });
        }

        self.detail_loading = true;
        let generation = self.detail_generation;
        let backend = self.backend.clone();
        let tx = self.message_tx.clone();
        let id = id.to_string();

        tokio::spawn(async move {
            match backend.show(&id).await {
                Ok(detail) => {
                    let _ = tx.send(AppMessage::DetailLoaded { generation, detail });
                }
                Err(e) => {
                    let _ = tx.send(AppMessage::Error(e.to_string()));
                }
            }
        });
    }

    /// Load packages for the selected setup script asynchronously.
    pub fn load_setup_packages(&mut self, script_idx: usize) {
        let script = match self.setup_scripts.get(script_idx) {
            Some(s) => s,
            None => return,
        };
        let path = match &script.windows {
            Some(p) => p.clone(),
            None => {
                self.setup_packages.clear();
                self.setup_packages_loading = false;
                self.set_status(format!("{} — WSL only (no Windows packages)", script.name));
                return;
            }
        };
        self.setup_packages_loading = true;
        self.setup_packages.clear();
        self.set_status(format!("Loading packages for {}...", script.name));
        let tx = self.message_tx.clone();

        tokio::spawn(async move {
            let result = tokio::task::spawn_blocking(move || {
                crate::quicksetup::fetch_script_packages(&path)
            })
            .await;

            match result {
                Ok(Ok(packages)) => {
                    let _ = tx.send(AppMessage::SetupPackagesLoaded { packages });
                }
                Ok(Err(e)) => {
                    let _ = tx.send(AppMessage::Error(e.to_string()));
                    let _ = tx.send(AppMessage::SetupPackagesLoaded {
                        packages: Vec::new(),
                    });
                }
                Err(e) => {
                    let _ = tx.send(AppMessage::Error(e.to_string()));
                    let _ = tx.send(AppMessage::SetupPackagesLoaded {
                        packages: Vec::new(),
                    });
                }
            }
        });
    }

    pub fn execute_operation(&self, op: Operation) {
        let backend = self.backend.clone();
        let tx = self.message_tx.clone();

        tokio::spawn(async move {
            let result = match &op {
                Operation::Install { id, version } => backend.install(id, version.as_deref()).await,
                Operation::Uninstall { id } => backend.uninstall(id).await,
                Operation::Upgrade { id } => backend.upgrade(id).await,
                Operation::BatchUpgrade { ids } => {
                    // Execute sequentially to avoid Windows Installer conflicts
                    let total = ids.len();
                    let mut failures: Vec<String> = Vec::new();
                    for (i, id) in ids.iter().enumerate() {
                        let _ = tx.send(AppMessage::StatusUpdate(format!(
                            "Upgrading {}/{}: {}...",
                            i + 1,
                            total,
                            id
                        )));
                        if let Err(e) = backend.upgrade(id).await {
                            failures.push(format!("{}: {}", id, e));
                        }
                    }
                    if failures.is_empty() {
                        Ok(format!("All {} packages upgraded successfully", total))
                    } else {
                        Err(anyhow::anyhow!(
                            "{}/{} succeeded, {} failed: {}",
                            total - failures.len(),
                            total,
                            failures.len(),
                            failures.join("; ")
                        ))
                    }
                }
                Operation::BatchInstall { ids } => {
                    let total = ids.len();
                    let mut failures: Vec<String> = Vec::new();
                    for (i, id) in ids.iter().enumerate() {
                        let _ = tx.send(AppMessage::StatusUpdate(format!(
                            "Installing {}/{}: {}...",
                            i + 1,
                            total,
                            id
                        )));
                        if let Err(e) = backend.install(id, None).await {
                            failures.push(format!("{}: {}", id, e));
                        }
                    }
                    if failures.is_empty() {
                        Ok(format!("All {} packages installed successfully", total))
                    } else {
                        Err(anyhow::anyhow!(
                            "{}/{} succeeded, {} failed: {}",
                            total - failures.len(),
                            total,
                            failures.len(),
                            failures.join("; ")
                        ))
                    }
                }
                Operation::ApplyConfiguration { name, script_path } => {
                    let _ = tx.send(AppMessage::StatusUpdate(
                        format!("Downloading {}...", name),
                    ));

                    // Fetch the DSC file via gh CLI to a temp file
                    let api_path = format!(
                        "repos/crutkas/QuickSetupScripts/contents/{}",
                        script_path
                    );
                    let fetch_result = tokio::task::spawn_blocking(move || {
                        let temp_dir = std::env::temp_dir();
                        let temp_file = temp_dir.join("winget-tui-config.dsc.yaml");

                        let output = std::process::Command::new("gh")
                            .args(["api", &api_path, "--jq", ".content | @base64d"])
                            .stdin(std::process::Stdio::null())
                            .stdout(std::process::Stdio::piped())
                            .stderr(std::process::Stdio::piped())
                            .output()?;

                        if !output.status.success() {
                            let stderr = String::from_utf8_lossy(&output.stderr);
                            anyhow::bail!("Failed to download config: {}", stderr.trim());
                        }

                        std::fs::write(&temp_file, &output.stdout)?;

                        // Run winget configure — pipe all stdio to prevent
                        // terminal conflicts with the TUI's raw mode
                        let configure = std::process::Command::new("winget")
                            .args([
                                "configure",
                                temp_file.to_str().unwrap_or(""),
                                "--accept-configuration-agreements",
                                "--disable-interactivity",
                            ])
                            .stdin(std::process::Stdio::null())
                            .stdout(std::process::Stdio::piped())
                            .stderr(std::process::Stdio::piped())
                            .output()?;

                        let _ = std::fs::remove_file(&temp_file);

                        let stdout = String::from_utf8_lossy(&configure.stdout);

                        // Parse results from output
                        let result = crate::quicksetup::parse_configuration_output(&stdout);
                        if result.failed == 0 && result.applied > 0 {
                            Ok(format!("Configuration applied ({} items)", result.applied))
                        } else if result.applied > 0 && result.failed > 0 {
                            let mut msg = format!("{} applied, {} failed\n", result.applied, result.failed);
                            for f in &result.failures {
                                msg.push_str(&format!("\n  {}", f));
                            }
                            if result.needs_admin {
                                msg.push_str("\n\nRun as Administrator for full setup.");
                            }
                            Err(anyhow::anyhow!("{}", msg))
                        } else if result.needs_admin {
                            Err(anyhow::anyhow!(
                                "This configuration requires Administrator privileges"
                            ))
                        } else if configure.status.success() {
                            Ok("Configuration applied successfully".to_string())
                        } else {
                            let stderr = String::from_utf8_lossy(&configure.stderr);
                            let msg = if stderr.trim().is_empty() {
                                stdout.trim().to_string()
                            } else {
                                stderr.trim().to_string()
                            };
                            let msg = if msg.len() > 200 {
                                format!("{}...", &msg[..200])
                            } else {
                                msg
                            };
                            Err(anyhow::anyhow!("{}", msg))
                        }
                    })
                    .await;

                    match fetch_result {
                        Ok(result) => result,
                        Err(e) => Err(anyhow::anyhow!("Task failed: {}", e)),
                    }
                }
            };

            let op_result = match result {
                Ok(msg) => OpResult {
                    operation: op,
                    success: true,
                    message: msg,
                },
                Err(e) => OpResult {
                    operation: op,
                    success: false,
                    message: e.to_string(),
                },
            };

            let _ = tx.send(AppMessage::OperationComplete(op_result));
        });
    }

    pub fn process_messages(&mut self) {
        while let Ok(msg) = self.message_rx.try_recv() {
            match msg {
                AppMessage::PackagesLoaded {
                    generation,
                    packages,
                } => {
                    // Discard stale results from a previous view/search
                    if generation < self.view_generation {
                        continue;
                    }
                    self.packages = packages;
                    self.apply_filter();
                    self.loading = false;
                    let count = self.filtered_packages.len();
                    self.set_status(format!(
                        "{count} package{} found",
                        if count == 1 { "" } else { "s" }
                    ));
                    // Auto-load detail for first selected package
                    if let Some(pkg) = self.selected_package() {
                        let id = pkg.id.clone();
                        self.load_detail(&id);
                    }
                }
                AppMessage::DetailLoaded { generation, detail } => {
                    // Discard stale detail from a previous selection
                    if generation < self.detail_generation {
                        continue;
                    }
                    // Merge: if winget show returned empty fields, keep pre-populated data
                    let merged = if let Some(existing) = &self.detail {
                        detail.merge_over(existing)
                    } else {
                        detail
                    };
                    // Cache for instant retrieval on revisit
                    if !merged.id.is_empty() {
                        self.detail_cache.insert(merged.id.clone(), merged.clone());
                    }
                    self.detail = Some(merged);
                    self.detail_loading = false;
                }
                AppMessage::SetupPackagesLoaded { packages } => {
                    self.setup_packages = packages;
                    self.setup_packages_loading = false;
                    let count = self.setup_packages.len();
                    if count > 0 {
                        self.set_status(format!(
                            "{} package{} to install",
                            count,
                            if count == 1 { "" } else { "s" }
                        ));
                    }
                }
                AppMessage::OperationComplete(result) => {
                    // Invalidate cache for the affected package(s)
                    match &result.operation {
                        Operation::Install { id, .. }
                        | Operation::Uninstall { id }
                        | Operation::Upgrade { id } => {
                            self.detail_cache.remove(id);
                        }
                        Operation::BatchUpgrade { ids } => {
                            for id in ids {
                                self.detail_cache.remove(id);
                            }
                            self.selected_packages.clear();
                        }
                        Operation::BatchInstall { ids } => {
                            for id in ids {
                                self.detail_cache.remove(id);
                            }
                        }
                        Operation::ApplyConfiguration { .. } => {
                            // No winget packages to invalidate
                        }
                    }
                    if result.success {
                        self.set_status(format!("{} — done", result.operation));
                    } else {
                        self.set_status(format!("{} — failed", result.operation));
                        self.info_dialog = Some(InfoDialog {
                            title: format!("{} — failed", result.operation),
                            message: result.message.clone(),
                        });
                    }
                    self.loading = false;
                    // Refresh the view after operation completes (skip for QuickSetup)
                    if self.mode != AppMode::QuickSetup {
                        self.refresh_view();
                    }
                }
                AppMessage::Error(msg) => {
                    self.set_status(format!("Error: {msg}"));
                    self.loading = false;
                }
                AppMessage::StatusUpdate(msg) => {
                    self.set_status(msg);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use anyhow::Result;
    use async_trait::async_trait;

    use super::*;
    use crate::backend::WingetBackend;
    use crate::models::{Package, PackageDetail, Source};

    /// Minimal backend that records `show` calls
    struct SpyBackend {
        show_calls: std::sync::Mutex<Vec<String>>,
    }

    impl SpyBackend {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                show_calls: std::sync::Mutex::new(Vec::new()),
            })
        }

        fn show_calls(&self) -> Vec<String> {
            self.show_calls.lock().unwrap().clone()
        }
    }

    #[async_trait]
    impl WingetBackend for SpyBackend {
        async fn search(&self, _: &str, _: Option<&str>) -> Result<Vec<Package>> {
            Ok(vec![])
        }
        async fn list_installed(&self, _: Option<&str>) -> Result<Vec<Package>> {
            Ok(vec![])
        }
        async fn list_upgrades(&self, _: Option<&str>) -> Result<Vec<Package>> {
            Ok(vec![])
        }
        async fn show(&self, id: &str) -> Result<PackageDetail> {
            self.show_calls.lock().unwrap().push(id.to_string());
            Ok(PackageDetail::default())
        }
        async fn install(&self, _: &str, _: Option<&str>) -> Result<String> {
            Ok(String::new())
        }
        async fn uninstall(&self, _: &str) -> Result<String> {
            Ok(String::new())
        }
        async fn upgrade(&self, _: &str) -> Result<String> {
            Ok(String::new())
        }
        async fn list_sources(&self) -> Result<Vec<Source>> {
            Ok(vec![])
        }
    }

    fn make_app(backend: Arc<dyn WingetBackend>) -> App {
        App::new(backend)
    }

    #[test]
    fn load_detail_skips_truncated_id() {
        let spy = SpyBackend::new();
        let mut app = make_app(spy.clone() as Arc<dyn WingetBackend>);
        let truncated = "MSIX\\bsky.app-C52C8C38_1.0.0.0_neutr\u{2026}";
        app.load_detail(truncated);
        // detail_generation must NOT have been incremented (we returned before touching it)
        assert_eq!(
            app.detail_generation, 0,
            "generation should be unchanged for truncated id"
        );
        // No show call should have been enqueued
        assert!(
            spy.show_calls().is_empty(),
            "winget show must not be called for truncated id"
        );
    }

    #[tokio::test]
    async fn load_detail_proceeds_for_normal_id() {
        let spy = SpyBackend::new();
        let mut app = make_app(spy.clone() as Arc<dyn WingetBackend>);
        app.load_detail("Google.Chrome");
        // detail_generation was incremented — an async fetch was started
        assert_eq!(
            app.detail_generation, 1,
            "generation should advance for a normal id"
        );
    }

    #[test]
    fn quicksetup_initial_state() {
        let spy = SpyBackend::new();
        let app = make_app(spy as Arc<dyn WingetBackend>);
        assert!(app.setup_scripts.is_empty());
        assert!(app.setup_packages.is_empty());
        assert_eq!(app.setup_selected, 0);
        assert!(!app.setup_packages_loading);
    }
}
