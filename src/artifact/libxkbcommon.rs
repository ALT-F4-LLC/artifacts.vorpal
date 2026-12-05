use crate::artifact::{meson_tools::BaseBuildTools, xkeyboard_config::XkeyboardConfig};
use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{get_env_key, step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Libxkbcommon<'a> {
    xkeyboard_config: Option<&'a str>,
}

impl<'a> Libxkbcommon<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_xkeyboard_config(mut self, digest: &'a str) -> Self {
        self.xkeyboard_config = Some(digest);
        self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let tools = BaseBuildTools::build(context).await?;
        let xkeyboard_config = match self.xkeyboard_config {
            Some(digest) => digest.to_string(),
            None => XkeyboardConfig::new().build(context).await?,
        };
        let name = "libxkbcommon";
        let version = "1.8.1";
        let path = format!(
            "https://github.com/xkbcommon/libxkbcommon/archive/refs/tags/xkbcommon-{version}.tar.gz"
        );
        let source = ArtifactSource::new(name, &path).build();
        let meson_path = get_env_key(&tools.meson);
        let ninja_path = get_env_key(&tools.ninja);
        let pkg_config_path = get_env_key(&tools.pkg_config);
        let cpython_path = get_env_key(&tools.cpython);
        let xkb_path = get_env_key(&xkeyboard_config);
        let script = formatdoc! {"
            mkdir -p \"$VORPAL_OUTPUT\"
            export PATH=\"{meson_path}/bin:{ninja_path}/bin:{pkg_config_path}/bin:{cpython_path}/bin:$PATH\"
            export PKG_CONFIG_PATH=\"{xkb_path}/share/pkgconfig\"
            pushd ./source/{name}/libxkbcommon-xkbcommon-{version}
            meson setup build --prefix=\"$VORPAL_OUTPUT\" --libdir=lib --buildtype=release \
                -Denable-x11=false -Denable-wayland=false -Denable-docs=false \
                -Denable-tools=false -Denable-bash-completion=false \
                -Denable-xkbregistry=false \
                -Dxkb-config-root=\"{xkb_path}/share/X11/xkb\"
            ninja -C build
            meson install -C build --no-rebuild
            test -f \"$VORPAL_OUTPUT/lib/pkgconfig/xkbcommon.pc\"",
        };
        let steps = vec![
            step::shell(
                context,
                &[
                    tools.meson,
                    tools.ninja,
                    tools.pkg_config,
                    tools.cpython,
                    xkeyboard_config,
                ],
                &[],
                script,
                &[],
            )
            .await?,
        ];
        Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
            .with_aliases(vec![format!("{name}:{version}")])
            .with_sources(vec![source])
            .build(context)
            .await
    }
}
