use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Btop;

impl Btop {
    pub fn new() -> Self {
        Self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let name = "btop";
        let version = "1.4.8";

        let source_arch = match context.get_system() {
            Aarch64Linux => "aarch64",
            X8664Linux => "x86_64",
            _ => return Err(anyhow::anyhow!("Unsupported system for {name} artifact")),
        };

        let source_path = format!(
            "https://github.com/aristocratos/btop/releases/download/v{version}/{name}-{source_arch}-unknown-linux-musl.tar.gz"
        );

        let source = ArtifactSource::new(name, &source_path).build();

        let step_script = formatdoc! {"
            pushd ./source/{name}/btop
            make install PREFIX=\"$VORPAL_OUTPUT\"

            test -x \"$VORPAL_OUTPUT/bin/{name}\"
            test -f \"$VORPAL_OUTPUT/share/btop/themes/nord.theme\"",
        };

        let steps = vec![step::shell(context, &[], &[], step_script, &[]).await?];
        let systems = vec![Aarch64Linux, X8664Linux];

        Artifact::new(name, steps, systems)
            .with_aliases(vec![format!("{name}:{version}")])
            .with_sources(vec![source])
            .build(context)
            .await
    }
}
