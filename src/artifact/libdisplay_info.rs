use crate::artifact::meson_tools::BaseBuildTools;
use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{get_env_key, step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct LibdisplayInfo;

impl LibdisplayInfo {
    pub fn new() -> Self {
        Self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let tools = BaseBuildTools::build(context).await?;
        let name = "libdisplay-info";
        let version = "0.3.0";
        let path = format!(
            "https://gitlab.freedesktop.org/emersion/libdisplay-info/-/releases/{version}/downloads/{name}-{version}.tar.xz"
        );
        let hwdata_path = "https://github.com/vcrhonek/hwdata/archive/refs/tags/v0.394.tar.gz";
        let source = ArtifactSource::new(name, &path).build();
        let hwdata_source = ArtifactSource::new("hwdata", hwdata_path).build();
        let meson_path = get_env_key(&tools.meson);
        let ninja_path = get_env_key(&tools.ninja);
        let pkg_config_path = get_env_key(&tools.pkg_config);
        let cpython_path = get_env_key(&tools.cpython);
        let script = formatdoc! {"
            mkdir -p \"$VORPAL_OUTPUT\" \"$PWD/pc\"
            HWDATA_DIR=\"$PWD/source/hwdata/hwdata-0.394\"
            cat > \"$PWD/pc/hwdata.pc\" <<EOF
            prefix=$HWDATA_DIR
            pkgdatadir=$HWDATA_DIR
            Name: hwdata
            Description: Hardware identification and configuration data
            Version: 0.394
            EOF
            export PATH=\"{meson_path}/bin:{ninja_path}/bin:{pkg_config_path}/bin:{cpython_path}/bin:$PATH\"
            export PKG_CONFIG_PATH=\"$PWD/pc:/usr/lib/pkgconfig\"
            pushd ./source/{name}/{name}-{version}
            meson setup build --prefix=\"$VORPAL_OUTPUT\" --libdir=lib --buildtype=release
            ninja -C build
            meson install -C build --no-rebuild
            test -f \"$VORPAL_OUTPUT/lib/pkgconfig/libdisplay-info.pc\"",
        };
        let steps = vec![
            step::shell(
                context,
                &[tools.meson, tools.ninja, tools.pkg_config, tools.cpython],
                &[],
                script,
                &[],
            )
            .await?,
        ];
        Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
            .with_aliases(vec![format!("{name}:{version}")])
            .with_sources(vec![source, hwdata_source])
            .build(context)
            .await
    }
}
