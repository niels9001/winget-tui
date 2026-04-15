use serde::Deserialize;

// ── Data models ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct SetupManifest {
    pub scripts: Vec<SetupScript>,
    #[allow(dead_code)]
    #[serde(default)]
    pub combos: Vec<SetupCombo>,
    // Allow unknown fields (e.g., "personas", "version") without failing
}

#[derive(Debug, Clone, Deserialize)]
pub struct SetupScript {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    #[allow(dead_code)]
    pub tags: Vec<String>,
    pub windows: Option<String>,
    pub icon: String,
    #[serde(rename = "onboardingUrl")]
    pub onboarding_url: String,
}

#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct SetupCombo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub includes: Vec<String>,
    #[serde(rename = "onboardingUrl")]
    pub onboarding_url: String,
    pub windows: Option<String>,
    pub icon: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResourceKind {
    App,     // WinGetPackage
    Setting, // DeveloperMode, Registry, WindowsExplorer, etc.
}

#[derive(Debug, Clone)]
pub struct ScriptPackage {
    pub id: String,
    pub description: String,
    pub kind: ResourceKind,
}

// ── Embedded manifest ──────────────────────────────────────────────────────

const MANIFEST_JSON: &str = r#"{
  "version": "1.0",
  "scripts": [
    {"id":"essentials","name":"Developer Essentials","description":"Git, VS Code, Terminal, PowerShell 7, Oh My Posh","category":"essentials","tags":["git","vscode","terminal","powershell","oh-my-posh"],"windows":"scripts/essentials/essentials_windows.winget","wsl":null,"icon":"🚀","onboardingUrl":"https://learn.microsoft.com/en-us/windows/dev-environment/"},
    {"id":"windows-settings","name":"Windows Developer Settings","description":"Developer Mode, long paths, file extensions, dark mode","category":"essentials","tags":["developer-mode","long-paths","file-extensions","dark-mode","settings"],"windows":"scripts/windows-settings/developer-settings_windows.winget","wsl":null,"icon":"⚙️","onboardingUrl":"https://learn.microsoft.com/en-us/windows/apps/get-started/enable-your-device-for-development"},
    {"id":"nodejs","name":"Node.js","description":"Node.js LTS, npm, nvm, VS Code JS extensions","category":"languages","tags":["node","nodejs","npm","nvm","javascript","typescript"],"windows":"scripts/nodejs/nodejs_windows.winget","wsl":"scripts/nodejs/nodejs_wsl.sh","icon":"🟢","onboardingUrl":"https://nodejs.org/en/download"},
    {"id":"python","name":"Python","description":"Python 3.x, pip, venv, VS Code Python ext","category":"languages","tags":["python","pip","venv","python3"],"windows":"scripts/python/python_windows.winget","wsl":"scripts/python/python_wsl.sh","icon":"🐍","onboardingUrl":"https://www.python.org/downloads/windows/"},
    {"id":"rust","name":"Rust","description":"Rustup, cargo, VS Code rust-analyzer","category":"languages","tags":["rust","rustup","cargo","rust-analyzer"],"windows":"scripts/rust/rust_windows.winget","wsl":"scripts/rust/rust_wsl.sh","icon":"🦀","onboardingUrl":"https://www.rust-lang.org/tools/install"},
    {"id":"go","name":"Go","description":"Go, VS Code Go extension","category":"languages","tags":["go","golang"],"windows":"scripts/go/go_windows.winget","wsl":"scripts/go/go_wsl.sh","icon":"🐹","onboardingUrl":"https://go.dev/doc/install"},
    {"id":"dotnet","name":".NET","description":".NET SDK, VS Code C# extensions","category":"languages","tags":["dotnet","csharp","c#","fsharp"],"windows":"scripts/dotnet/dotnet_windows.winget","wsl":"scripts/dotnet/dotnet_wsl.sh","icon":"🟣","onboardingUrl":"https://learn.microsoft.com/en-us/dotnet/core/install/windows"},
    {"id":"cpp","name":"C/C++","description":"MSVC / GCC, CMake, VS Code C++ ext","category":"languages","tags":["c","cpp","c++","msvc","gcc","cmake"],"windows":"scripts/cpp/cpp_windows.winget","wsl":"scripts/cpp/cpp_wsl.sh","icon":"⚡","onboardingUrl":"https://learn.microsoft.com/en-us/cpp/build/vscpp-step-0-installation"},
    {"id":"java-kotlin","name":"Java & Kotlin","description":"JDK, Gradle, VS Code Java ext","category":"languages","tags":["java","kotlin","jdk","gradle","jvm"],"windows":"scripts/java-kotlin/java-kotlin_windows.winget","wsl":"scripts/java-kotlin/java-kotlin_wsl.sh","icon":"☕","onboardingUrl":"https://learn.microsoft.com/en-us/java/openjdk/install"},
    {"id":"ruby-rails","name":"Ruby on Rails","description":"Ruby, Rails, Bundler, PostgreSQL","category":"languages","tags":["ruby","rails","bundler","postgresql"],"windows":null,"wsl":"scripts/ruby-rails/ruby-rails_wsl.sh","icon":"💎","onboardingUrl":"https://guides.rubyonrails.org/getting_started.html"},
    {"id":"php-laravel","name":"PHP & Laravel","description":"PHP, Composer, Laravel","category":"languages","tags":["php","laravel","composer"],"windows":null,"wsl":"scripts/php-laravel/php-laravel_wsl.sh","icon":"🐘","onboardingUrl":"https://laravel.com/docs/installation"},
    {"id":"react-native","name":"React Native","description":"React Native CLI, Android Studio, JDK","category":"mobile","tags":["react-native","android","mobile","javascript"],"windows":"scripts/react-native/react-native_windows.winget","wsl":null,"icon":"📱","onboardingUrl":"https://reactnative.dev/docs/set-up-your-environment"},
    {"id":"flutter","name":"Flutter","description":"Flutter SDK, Dart, Android Studio","category":"mobile","tags":["flutter","dart","android","mobile"],"windows":"scripts/flutter/flutter_windows.winget","wsl":null,"icon":"🦋","onboardingUrl":"https://docs.flutter.dev/get-started/install/windows/mobile"},
    {"id":"dotnet-maui","name":".NET MAUI","description":".NET MAUI workload, Android SDK","category":"mobile","tags":["maui","dotnet","android","mobile","xamarin"],"windows":"scripts/dotnet-maui/dotnet-maui_windows.winget","wsl":null,"icon":"📲","onboardingUrl":"https://learn.microsoft.com/en-us/dotnet/maui/get-started/installation"},
    {"id":"docker","name":"Docker","description":"Docker Desktop, Docker Compose","category":"cloud","tags":["docker","containers","docker-compose"],"windows":"scripts/docker/docker_windows.winget","wsl":"scripts/docker/docker_wsl.sh","icon":"🐳","onboardingUrl":"https://docs.docker.com/desktop/setup/install/windows-install/"},
    {"id":"kubernetes","name":"Kubernetes","description":"kubectl, Helm, k3d, Lens","category":"cloud","tags":["kubernetes","k8s","kubectl","helm","k3d","lens"],"windows":"scripts/kubernetes/kubernetes_windows.winget","wsl":"scripts/kubernetes/kubernetes_wsl.sh","icon":"☸️","onboardingUrl":"https://kubernetes.io/docs/tasks/tools/install-kubectl-windows/"},
    {"id":"terraform","name":"Terraform","description":"Terraform, VS Code HCL extension","category":"cloud","tags":["terraform","hcl","iac","infrastructure"],"windows":"scripts/terraform/terraform_windows.winget","wsl":"scripts/terraform/terraform_wsl.sh","icon":"🏗️","onboardingUrl":"https://developer.hashicorp.com/terraform/install"},
    {"id":"azure","name":"Azure","description":"Azure CLI, Azure Developer CLI (azd), Functions Core Tools, Azurite","category":"cloud","tags":["azure","az-cli","azd","functions","azurite","microsoft"],"windows":"scripts/azure/azure_windows.winget","wsl":"scripts/azure/azure_wsl.sh","icon":"☁️","onboardingUrl":"https://learn.microsoft.com/en-us/cli/azure/install-azure-cli-windows"},
    {"id":"aws","name":"AWS","description":"AWS CLI, SAM CLI, CDK","category":"cloud","tags":["aws","amazon","sam","cdk","cloud"],"windows":"scripts/aws/aws_windows.winget","wsl":"scripts/aws/aws_wsl.sh","icon":"🔶","onboardingUrl":"https://docs.aws.amazon.com/cli/latest/userguide/getting-started-install.html"},
    {"id":"data-science","name":"Data Science","description":"Jupyter, pandas, numpy, scikit-learn, matplotlib","category":"data","tags":["jupyter","pandas","numpy","scikit-learn","matplotlib","data-science","ml"],"windows":"scripts/data-science/data-science_windows.winget","wsl":"scripts/data-science/data-science_wsl.sh","icon":"📊","onboardingUrl":"https://jupyter.org/install"},
    {"id":"unity","name":"Unity","description":"Unity Hub, Unity Editor","category":"gamedev","tags":["unity","game-engine","gamedev","3d"],"windows":"scripts/unity/unity_windows.winget","wsl":null,"icon":"🎮","onboardingUrl":"https://docs.unity3d.com/hub/InstallHub.html"},
    {"id":"godot","name":"Godot","description":"Godot Engine, .NET variant","category":"gamedev","tags":["godot","game-engine","gamedev","open-source"],"windows":"scripts/godot/godot_windows.winget","wsl":null,"icon":"🤖","onboardingUrl":"https://docs.godotengine.org/en/stable/getting_started/introduction/index.html"},
    {"id":"powershell-scripting","name":"PowerShell Scripting","description":"PowerShell 7, PSReadLine, posh-git","category":"tools","tags":["powershell","psreadline","posh-git","scripting"],"windows":"scripts/powershell-scripting/powershell-scripting_windows.winget","wsl":null,"icon":"🔧","onboardingUrl":"https://learn.microsoft.com/en-us/powershell/scripting/install/installing-powershell-on-windows"},
    {"id":"terminal-customization","name":"Terminal Customization","description":"Windows Terminal themes, Nerd Fonts, Starship prompt","category":"tools","tags":["terminal","themes","nerd-fonts","starship","customization"],"windows":"scripts/terminal-customization/terminal-customization_windows.winget","wsl":"scripts/terminal-customization/terminal-customization_wsl.sh","icon":"🎨","onboardingUrl":"https://starship.rs/guide/#step-1-install-starship"},
    {"id":"embedded-iot","name":"Embedded & IoT","description":"Arduino CLI, PlatformIO, embedded development toolchain","category":"tools","tags":["embedded","iot","arduino","platformio","microcontroller"],"windows":"scripts/embedded-iot/embedded-iot_windows.winget","wsl":"scripts/embedded-iot/embedded-iot_wsl.sh","icon":"🔌","onboardingUrl":"https://arduino.github.io/arduino-cli/latest/installation/"},
    {"id":"aspire","name":"Aspire","description":"Aspire CLI, .NET SDK, Node.js, Docker — for C# and TypeScript","category":"cloud","tags":["aspire","dotnet","cloud-native","distributed","observability","docker","typescript"],"windows":"scripts/aspire/aspire_windows.winget","wsl":"scripts/aspire/aspire_wsl.sh","icon":"💜","onboardingUrl":"https://aspire.dev/get-started/prerequisites/"},
    {"id":"foundry-local","name":"Foundry Local","description":"Run AI models on-device with Microsoft Foundry Local","category":"data","tags":["ai","llm","foundry","local","on-device","gpu","npu","machine-learning"],"windows":"scripts/foundry-local/foundry-local_windows.winget","wsl":null,"icon":"🧠","onboardingUrl":"https://learn.microsoft.com/en-us/azure/foundry-local/get-started"},
    {"id":"mac-comfort-shell","name":"Mac Comfort Shell","description":"Make WSL feel like macOS — zsh, Homebrew, modern CLI tools, Mac shims","category":"tools","tags":["macos","mac","zsh","homebrew","wsl","terminal","comfort","shell"],"windows":"scripts/mac-comfort-shell/mac-comfort-shell_windows.winget","wsl":"scripts/mac-comfort-shell/mac-comfort-shell_wsl.sh","icon":"🍎","onboardingUrl":"https://github.com/shanselman/MacLikeWSLComfortShell"}
  ],
  "combos": [
    {"id":"fullstack-js","name":"Full-Stack JavaScript","description":"Node + Docker + Terraform combo","includes":["nodejs","docker","terraform"],"onboardingUrl":"https://learn.microsoft.com/en-us/windows/dev-environment/javascript/","windows":"scripts/combos/fullstack-js_windows.winget","icon":"🌐"},
    {"id":"cloud-native","name":"Cloud Native","description":"Docker + K8s + Terraform + Azure combo","includes":["docker","kubernetes","terraform","azure"],"onboardingUrl":"https://learn.microsoft.com/en-us/dotnet/architecture/cloud-native/","windows":"scripts/combos/cloud-native_windows.winget","icon":"☁️"},
    {"id":"data-scientist","name":"Data Scientist","description":"Python + Jupyter + Docker combo","includes":["python","data-science","docker"],"onboardingUrl":"https://learn.microsoft.com/en-us/windows/python/beginners","windows":"scripts/combos/data-scientist_windows.winget","icon":"🔬"}
  ]
}"#;

/// Load the manifest — tries to fetch latest from GitHub, falls back to embedded.
pub fn load_manifest() -> SetupManifest {
    match fetch_manifest_from_github() {
        Ok(manifest) => manifest,
        Err(_) => {
            serde_json::from_str(MANIFEST_JSON).expect("embedded manifest JSON is invalid")
        }
    }
}

/// Fetch the latest manifest.json from GitHub via gh CLI.
fn fetch_manifest_from_github() -> anyhow::Result<SetupManifest> {
    let output = std::process::Command::new("gh")
        .args([
            "api",
            "repos/crutkas/QuickSetupScripts/contents/manifest.json",
            "--jq",
            ".content | @base64d",
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("gh api failed: {}", stderr.trim());
    }

    let content = String::from_utf8_lossy(&output.stdout);
    let manifest: SetupManifest = serde_json::from_str(&content)?;
    Ok(manifest)
}

/// Category display order and labels.
pub const CATEGORIES: &[(&str, &str)] = &[
    ("essentials", "Essentials"),
    ("languages", "Languages"),
    ("mobile", "Mobile"),
    ("cloud", "Cloud & DevOps"),
    ("data", "Data & AI"),
    ("gamedev", "Game Dev"),
    ("tools", "Tools"),
];

pub fn category_label(key: &str) -> &'static str {
    CATEGORIES
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, label)| *label)
        .unwrap_or("Other")
}

// ── Fetch & parse .winget DSC YAML ─────────────────────────────────────────

/// Fetch the .winget file from GitHub and parse WinGetPackage resources.
pub fn fetch_script_packages(script_path: &str) -> anyhow::Result<Vec<ScriptPackage>> {
    // Use gh CLI to fetch from private repo (handles auth automatically)
    let api_path = format!(
        "repos/crutkas/QuickSetupScripts/contents/{}",
        script_path
    );

    let output = std::process::Command::new("gh")
        .args(["api", &api_path, "--jq", ".content | @base64d"])
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Failed to fetch {}: {}", script_path, stderr.trim());
    }

    let content = String::from_utf8_lossy(&output.stdout);
    Ok(parse_winget_yaml(&content))
}

/// Parse DSC resources from a .winget YAML file.
///
/// WinGetPackage resources become `App` items (using the `id` from settings).
/// All other resource types (DeveloperMode, WindowsExplorer, Registry, etc.)
/// become `Setting` items (using the resource type name as ID).
fn parse_winget_yaml(content: &str) -> Vec<ScriptPackage> {
    let mut packages = Vec::new();
    let mut in_resource = false;
    let mut is_winget_pkg = false;
    let mut resource_type = String::new();
    let mut in_directives = false;
    let mut in_settings = false;
    let mut current_description = String::new();
    let mut current_id = String::new();

    for line in content.lines() {
        let trimmed = line.trim();

        // Detect a new resource block
        if trimmed.starts_with("- resource:") {
            // Flush previous resource
            if in_resource {
                let id = if is_winget_pkg && !current_id.is_empty() {
                    std::mem::take(&mut current_id)
                } else if !is_winget_pkg {
                    // Use the resource type as the ID for settings
                    resource_type
                        .rsplit('/')
                        .next()
                        .unwrap_or(&resource_type)
                        .to_string()
                } else {
                    String::new()
                };
                if !id.is_empty() && !current_description.is_empty() {
                    packages.push(ScriptPackage {
                        id,
                        description: std::mem::take(&mut current_description),
                        kind: if is_winget_pkg {
                            ResourceKind::App
                        } else {
                            ResourceKind::Setting
                        },
                    });
                }
            }

            resource_type = trimmed
                .strip_prefix("- resource:")
                .unwrap_or("")
                .trim()
                .to_string();
            is_winget_pkg = resource_type.contains("WinGetPackage");
            // Skip assertion resources (OsVersion checks etc.)
            in_resource = !resource_type.contains("OsVersion");
            in_directives = false;
            in_settings = false;
            current_description.clear();
            current_id.clear();
            continue;
        }

        if !in_resource {
            continue;
        }

        if trimmed == "directives:" {
            in_directives = true;
            in_settings = false;
            continue;
        }
        if trimmed == "settings:" {
            in_settings = true;
            in_directives = false;
            continue;
        }

        if in_directives && trimmed.starts_with("description:") {
            current_description = trimmed
                .strip_prefix("description:")
                .unwrap_or("")
                .trim()
                .to_string();
        }

        if in_settings && trimmed.starts_with("id:") {
            current_id = trimmed
                .strip_prefix("id:")
                .unwrap_or("")
                .trim()
                .to_string();
        }
    }

    // Flush last resource
    if in_resource {
        let id = if is_winget_pkg && !current_id.is_empty() {
            current_id
        } else if !is_winget_pkg {
            resource_type
                .rsplit('/')
                .next()
                .unwrap_or(&resource_type)
                .to_string()
        } else {
            String::new()
        };
        if !id.is_empty() && !current_description.is_empty() {
            packages.push(ScriptPackage {
                id,
                description: current_description,
                kind: if is_winget_pkg {
                    ResourceKind::App
                } else {
                    ResourceKind::Setting
                },
            });
        }
    }

    packages
}

// ── Configuration output parsing ───────────────────────────────────────────

/// Result of parsing winget configure output
pub struct ConfigurationResult {
    pub applied: usize,
    pub failed: usize,
    pub failures: Vec<String>,
    pub needs_admin: bool,
}

pub fn parse_configuration_output(stdout: &str) -> ConfigurationResult {
    let applied = stdout.matches("successfully applied").count();
    let failed = stdout.matches("failed while attempting").count();
    let needs_admin =
        stdout.contains("run as an Administrator") || stdout.contains("securityContext");

    let mut failures = Vec::new();
    let mut current_name = String::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        // Resource names appear on their own line before status
        if !trimmed.is_empty()
            && !trimmed.starts_with('-')
            && !trimmed.starts_with('\\')
            && !trimmed.starts_with('|')
            && !trimmed.starts_with('/')
            && !trimmed.starts_with("Module:")
            && !trimmed.starts_with("http")
            && !trimmed.starts_with("Settings:")
            && !trimmed.starts_with("Because")
            && !trimmed.starts_with("You are")
            && !trimmed.contains(':')
            && trimmed.len() < 40
        {
            current_name = trimmed.to_string();
        }
        if trimmed.contains("failed while attempting") {
            failures.push(current_name.clone());
        }
        // Capture the reason line after a failure
        if !trimmed.is_empty()
            && !failures.is_empty()
            && failures.last().map(|f| f == &current_name).unwrap_or(false)
            && !trimmed.contains("failed while attempting")
            && !trimmed.starts_with('<')
            && !trimmed.starts_with('-')
            && trimmed.len() > 5
        {
            let last = failures.last_mut().unwrap();
            *last = format!("{}: {}", last, trimmed);
        }
    }

    ConfigurationResult {
        applied,
        failed,
        failures,
        needs_admin,
    }
}

// ── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_manifest_parses_scripts() {
        let manifest = load_manifest();
        assert!(!manifest.scripts.is_empty());
        assert_eq!(manifest.scripts[0].id, "essentials");
        assert_eq!(manifest.scripts[0].name, "Developer Essentials");
    }

    #[test]
    fn load_manifest_parses_combos() {
        let manifest = load_manifest();
        assert!(!manifest.combos.is_empty());
        assert_eq!(manifest.combos[0].id, "fullstack-js");
    }

    #[test]
    fn load_manifest_has_categories() {
        let manifest = load_manifest();
        let categories: Vec<&str> = manifest.scripts.iter().map(|s| s.category.as_str()).collect();
        assert!(categories.contains(&"essentials"));
        assert!(categories.contains(&"languages"));
        assert!(categories.contains(&"cloud"));
    }

    #[test]
    fn parse_winget_yaml_basic() {
        let yaml = r#"
properties:
  resources:
    - resource: Microsoft.WinGet.DSC/WinGetPackage
      directives:
        description: Install Git
      settings:
        id: Git.Git
    - resource: Microsoft.WinGet.DSC/WinGetPackage
      directives:
        description: Install VS Code
      settings:
        id: Microsoft.VisualStudioCode
"#;
        let packages = parse_winget_yaml(yaml);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].id, "Git.Git");
        assert_eq!(packages[0].description, "Install Git");
        assert_eq!(packages[0].kind, ResourceKind::App);
        assert_eq!(packages[1].id, "Microsoft.VisualStudioCode");
        assert_eq!(packages[1].description, "Install VS Code");
        assert_eq!(packages[1].kind, ResourceKind::App);
    }

    #[test]
    fn parse_winget_yaml_captures_settings_and_apps() {
        let yaml = r#"
    - resource: Microsoft.Windows.Developer/DeveloperMode
      directives:
        description: Enable Developer Mode
      settings:
        Ensure: Present
    - resource: Microsoft.WinGet.DSC/WinGetPackage
      directives:
        description: Install Node
      settings:
        id: OpenJS.NodeJS.LTS
"#;
        let packages = parse_winget_yaml(yaml);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].id, "DeveloperMode");
        assert_eq!(packages[0].kind, ResourceKind::Setting);
        assert_eq!(packages[1].id, "OpenJS.NodeJS.LTS");
        assert_eq!(packages[1].kind, ResourceKind::App);
    }

    #[test]
    fn parse_winget_yaml_empty() {
        let packages = parse_winget_yaml("");
        assert!(packages.is_empty());
    }

    #[test]
    fn category_label_known() {
        assert_eq!(category_label("essentials"), "Essentials");
        assert_eq!(category_label("languages"), "Languages");
        assert_eq!(category_label("cloud"), "Cloud & DevOps");
    }

    #[test]
    fn category_label_unknown() {
        assert_eq!(category_label("unknown-cat"), "Other");
    }

    #[test]
    fn wsl_only_scripts_have_no_windows_path() {
        let manifest = load_manifest();
        let ruby = manifest.scripts.iter().find(|s| s.id == "ruby-rails").unwrap();
        assert!(ruby.windows.is_none());
        let php = manifest.scripts.iter().find(|s| s.id == "php-laravel").unwrap();
        assert!(php.windows.is_none());
    }

    // ── parse_configuration_output tests ──────────────────────────────────

    #[test]
    fn parse_config_output_all_success() {
        let output = "OsVersion\n   Unit successfully applied.\nDeveloperMode\n   Unit successfully applied.\n";
        let result = parse_configuration_output(output);
        assert_eq!(result.applied, 2);
        assert_eq!(result.failed, 0);
        assert!(!result.needs_admin);
    }

    #[test]
    fn parse_config_output_partial_failure_admin() {
        let output = "OsVersion\n   Unit successfully applied.\nDeveloperMode\n   The configuration unit failed while attempting to apply the desired state.\nToggling Developer Mode requires this resource to be run as an Administrator.\n";
        let result = parse_configuration_output(output);
        assert_eq!(result.applied, 1);
        assert_eq!(result.failed, 1);
        assert!(result.needs_admin);
        assert!(!result.failures.is_empty());
    }

    #[test]
    fn parse_config_output_empty() {
        let result = parse_configuration_output("");
        assert_eq!(result.applied, 0);
        assert_eq!(result.failed, 0);
    }

    #[test]
    fn parse_config_output_all_failed() {
        let output = "DeveloperMode\n   The configuration unit failed while attempting to apply the desired state.\nNeeds admin.\nRegistry\n   The configuration unit failed while attempting to apply the desired state.\nBad param.\n";
        let result = parse_configuration_output(output);
        assert_eq!(result.applied, 0);
        assert_eq!(result.failed, 2);
    }

    // ── YAML parsing edge case tests ──────────────────────────────────────

    #[test]
    fn parse_winget_yaml_no_description() {
        let yaml = r#"
    - resource: Microsoft.WinGet.DSC/WinGetPackage
      settings:
        id: Git.Git
"#;
        let packages = parse_winget_yaml(yaml);
        // Without a description the parser requires both id AND description to be non-empty,
        // so the resource is skipped.
        assert!(packages.is_empty());
    }

    #[test]
    fn parse_winget_yaml_assertion_skipped() {
        let yaml = r#"
    - resource: Microsoft.Windows.Developer/OsVersion
      directives:
        description: Verify min OS version
      settings:
        MinVersion: '10.0.22000'
    - resource: Microsoft.WinGet.DSC/WinGetPackage
      directives:
        description: Install Git
      settings:
        id: Git.Git
"#;
        let packages = parse_winget_yaml(yaml);
        // OsVersion should be skipped, only Git should appear
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].id, "Git.Git");
    }

    #[test]
    fn parse_winget_yaml_settings_no_description_skipped() {
        // A setting resource with no description should be skipped
        let yaml = r#"
    - resource: Microsoft.Windows.Developer/DeveloperMode
      settings:
        Ensure: Present
"#;
        let packages = parse_winget_yaml(yaml);
        assert!(packages.is_empty());
    }
}
