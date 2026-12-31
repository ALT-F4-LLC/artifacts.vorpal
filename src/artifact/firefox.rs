use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Darwin, Aarch64Linux, X8664Darwin, X8664Linux},
    artifact::{step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Firefox;

impl Firefox {
    pub fn new() -> Self {
        Self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let name = "firefox";
        let version = "161.0.1";

        let (source_path, step_script) = match context.get_system() {
            Aarch64Darwin | X8664Darwin => {
                let path = format!(
                    "https://download-installer.cdn.mozilla.net/pub/firefox/releases/{version}/mac/en-US/Firefox%20{version}.pkg"
                );
                let script = formatdoc! {"
                    mkdir -pv \"$VORPAL_OUTPUT/bin\" \"$VORPAL_OUTPUT/lib/{name}\"
                    pushd ./source/{name}

                    pkg_path=$(find . -maxdepth 1 -type f -name '*.pkg' | head -n 1)
                    test -n \"$pkg_path\"
                    pkgutil --expand-full \"$pkg_path\" extracted

                    app_path=$(find extracted -type d -name Firefox.app | head -n 1)
                    test -d \"$app_path\"
                    cp -Rp \"$app_path\" \"$VORPAL_OUTPUT/lib/{name}/\"
                    popd

                    ln -s \"../lib/{name}/Firefox.app/Contents/MacOS/firefox\" \"$VORPAL_OUTPUT/bin/{name}\"
                    test -x \"$VORPAL_OUTPUT/bin/{name}\"
                    test -x \"$VORPAL_OUTPUT/lib/{name}/Firefox.app/Contents/MacOS/firefox\"",
                };
                (path, script)
            }
            Aarch64Linux | X8664Linux => {
                let source_arch = match context.get_system() {
                    Aarch64Linux => "linux-aarch64",
                    X8664Linux => "linux-x86_64",
                    _ => unreachable!(),
                };
                let path = format!(
                    "https://download-installer.cdn.mozilla.net/pub/firefox/releases/{version}/{source_arch}/en-US/{name}-{version}.tar.xz"
                );
                let script = formatdoc! {"
                    mkdir -pv \"$VORPAL_OUTPUT/bin\" \"$VORPAL_OUTPUT/lib/{name}\"
                    cp -pr ./source/{name}/firefox/. \"$VORPAL_OUTPUT/lib/{name}/\"

                    cat > \"$VORPAL_OUTPUT/bin/{name}\" <<'EOF'
                    #!/bin/sh
                    exec \"$(dirname \"$(readlink -f \"$0\")\")/../lib/{name}/firefox\" \"$@\"
                    EOF

                    chmod +x \"$VORPAL_OUTPUT/bin/{name}\"
                    test -x \"$VORPAL_OUTPUT/bin/{name}\"
                    test -x \"$VORPAL_OUTPUT/lib/{name}/firefox\"
                    test -x \"$VORPAL_OUTPUT/lib/{name}/firefox-bin\"",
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
