use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Darwin, Aarch64Linux, X8664Darwin, X8664Linux},
    artifact::{step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Vscode;

impl Vscode {
    pub fn new() -> Self {
        Self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let name = "vscode";
        let version = "1.149.0";

        let (source_path, step_script) = match context.get_system() {
            Aarch64Darwin | X8664Darwin => {
                let source_arch = match context.get_system() {
                    Aarch64Darwin => "darwin-arm64",
                    X8664Darwin => "darwin",
                    _ => unreachable!(),
                };
                let path =
                    format!("https://update.code.visualstudio.com/{version}/{source_arch}/stable");
                let script = formatdoc! {"
                    mkdir -pv \"$VORPAL_OUTPUT/bin\" \"$VORPAL_OUTPUT/lib/{name}\"
                    cp -Rp \"./source/{name}/Visual Studio Code.app\" \"$VORPAL_OUTPUT/lib/{name}/\"

                    ln -s \"../lib/{name}/Visual Studio Code.app/Contents/Resources/app/bin/code\" \"$VORPAL_OUTPUT/bin/code\"
                    ln -s \"../lib/{name}/Visual Studio Code.app/Contents/Resources/app/bin/code\" \"$VORPAL_OUTPUT/bin/vscode\"

                    test -x \"$VORPAL_OUTPUT/bin/code\"
                    test -x \"$VORPAL_OUTPUT/bin/vscode\"
                    test -x \"$VORPAL_OUTPUT/lib/{name}/Visual Studio Code.app/Contents/Resources/app/bin/code\"
                    if [ ! -x \"$VORPAL_OUTPUT/lib/{name}/Visual Studio Code.app/Contents/MacOS/Electron\" ] && [ ! -x \"$VORPAL_OUTPUT/lib/{name}/Visual Studio Code.app/Contents/MacOS/Code\" ]; then
                        echo 'ERROR: Visual Studio Code executable not found after extraction' >&2
                        exit 1
                    fi",
                };
                (path, script)
            }
            Aarch64Linux | X8664Linux => {
                let (source_arch, source_directory) = match context.get_system() {
                    Aarch64Linux => ("linux-arm64", "VSCode-linux-arm64"),
                    X8664Linux => ("linux-x64", "VSCode-linux-x64"),
                    _ => unreachable!(),
                };
                let path =
                    format!("https://update.code.visualstudio.com/{version}/{source_arch}/stable");
                let script = formatdoc! {"
                    mkdir -pv \"$VORPAL_OUTPUT/bin\" \"$VORPAL_OUTPUT/lib/{name}\"
                    cp -pr ./source/{name}/{source_directory}/. \"$VORPAL_OUTPUT/lib/{name}/\"

                    cat > \"$VORPAL_OUTPUT/bin/code\" <<'EOF'
                    #!/bin/sh
                    exec \"$(dirname \"$(readlink -f \"$0\")\")/../lib/{name}/bin/code\" \"$@\"
                    EOF

                    chmod +x \"$VORPAL_OUTPUT/bin/code\"
                    cp \"$VORPAL_OUTPUT/bin/code\" \"$VORPAL_OUTPUT/bin/vscode\"
                    test -x \"$VORPAL_OUTPUT/bin/code\"
                    test -x \"$VORPAL_OUTPUT/lib/{name}/bin/code\"
                    test -x \"$VORPAL_OUTPUT/lib/{name}/code\"",
                };
                (path, script)
            }
            _ => return Err(anyhow::anyhow!("Unsupported system for {name} artifact")),
        };

        let source = ArtifactSource::new(name, &source_path).build();

        let steps = vec![step::shell(context, &[], &[], step_script, &[]).await?];
        let systems = vec![Aarch64Darwin, Aarch64Linux, X8664Darwin, X8664Linux];

        Artifact::new(name, steps, systems)
            .with_aliases(vec![format!("{name}:{version}")])
            .with_sources(vec![source])
            .build(context)
            .await
    }
}
