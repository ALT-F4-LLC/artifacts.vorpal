use crate::artifact::meson_tools::{
    build_gperf, build_jinja2, build_libcap, build_systemd_libs, BaseBuildTools,
};
use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{get_env_key, step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Seatd<'a> {
    systemd_libs: Option<&'a str>,
}

impl<'a> Seatd<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_systemd_libs(mut self, digest: &'a str) -> Self {
        self.systemd_libs = Some(digest);
        self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let tools = BaseBuildTools::build(context).await?;
        let systemd_libs = match self.systemd_libs {
            Some(digest) => digest.to_string(),
            None => {
                let gperf = build_gperf(context).await?;
                let jinja2 = build_jinja2(context).await?;
                let libcap = build_libcap(context).await?;
                build_systemd_libs(
                    context,
                    &tools.cpython,
                    &tools.meson,
                    &tools.ninja,
                    &tools.pkg_config,
                    &gperf,
                    &jinja2,
                    &libcap,
                )
                .await?
            }
        };
        let name = "seatd";
        let version = "0.9.1";
        let path =
            format!("https://github.com/kennylevinsen/seatd/archive/refs/tags/{version}.tar.gz");
        let source = ArtifactSource::new(name, &path).build();
        let meson_path = get_env_key(&tools.meson);
        let ninja_path = get_env_key(&tools.ninja);
        let pkg_config_path = get_env_key(&tools.pkg_config);
        let cpython_path = get_env_key(&tools.cpython);
        let systemd_path = get_env_key(&systemd_libs);
        let script = formatdoc! {"
            mkdir -p \"$VORPAL_OUTPUT\"
            export PATH=\"{meson_path}/bin:{ninja_path}/bin:{pkg_config_path}/bin:{cpython_path}/bin:$PATH\"
            export PKG_CONFIG_PATH=\"{systemd_path}/lib/pkgconfig\"
            export CFLAGS=\"-I{systemd_path}/include\"
            export LDFLAGS=\"-L{systemd_path}/lib\"
            export LD_LIBRARY_PATH=\"{systemd_path}/lib\"
            pushd ./source/{name}/{name}-{version}
            meson setup build --prefix=\"$VORPAL_OUTPUT\" --libdir=lib --buildtype=release \
                -Dlibseat-logind=systemd -Dlibseat-builtin=enabled -Dserver=disabled \
                -Dexamples=disabled -Dman-pages=disabled
            ninja -C build
            meson install -C build --no-rebuild
            test -f \"$VORPAL_OUTPUT/lib/pkgconfig/libseat.pc\"",
        };
        let steps = vec![
            step::shell(
                context,
                &[
                    tools.meson,
                    tools.ninja,
                    tools.pkg_config,
                    tools.cpython,
                    systemd_libs,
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
