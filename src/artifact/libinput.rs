use crate::artifact::{
    libevdev::Libevdev,
    meson_tools::{build_gperf, build_jinja2, build_libcap, build_systemd_libs, BaseBuildTools},
    mtdev::Mtdev,
};
use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{get_env_key, step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Libinput<'a> {
    libevdev: Option<&'a str>,
    mtdev: Option<&'a str>,
    systemd_libs: Option<&'a str>,
}

impl<'a> Libinput<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_libevdev(mut self, digest: &'a str) -> Self {
        self.libevdev = Some(digest);
        self
    }

    pub fn with_mtdev(mut self, digest: &'a str) -> Self {
        self.mtdev = Some(digest);
        self
    }

    pub fn with_systemd_libs(mut self, digest: &'a str) -> Self {
        self.systemd_libs = Some(digest);
        self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let tools = BaseBuildTools::build(context).await?;
        let libevdev = match self.libevdev {
            Some(digest) => digest.to_string(),
            None => Libevdev::new().build(context).await?,
        };
        let mtdev = match self.mtdev {
            Some(digest) => digest.to_string(),
            None => Mtdev::new().build(context).await?,
        };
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
        let name = "libinput";
        let version = "1.28.1";
        let path = format!(
            "https://gitlab.freedesktop.org/libinput/libinput/-/archive/{version}/{name}-{version}.tar.gz"
        );
        let source = ArtifactSource::new(name, &path).build();
        let meson_path = get_env_key(&tools.meson);
        let ninja_path = get_env_key(&tools.ninja);
        let pkg_config_path = get_env_key(&tools.pkg_config);
        let cpython_path = get_env_key(&tools.cpython);
        let libevdev_path = get_env_key(&libevdev);
        let mtdev_path = get_env_key(&mtdev);
        let systemd_path = get_env_key(&systemd_libs);
        let script = formatdoc! {"
            mkdir -p \"$VORPAL_OUTPUT\"
            export PATH=\"{meson_path}/bin:{ninja_path}/bin:{pkg_config_path}/bin:{cpython_path}/bin:$PATH\"
            export PKG_CONFIG_PATH=\"{libevdev_path}/lib/pkgconfig:{mtdev_path}/lib/pkgconfig:{systemd_path}/lib/pkgconfig\"
            export CFLAGS=\"-I{libevdev_path}/include -I{mtdev_path}/include -I{systemd_path}/include\"
            export LDFLAGS=\"-Wl,--disable-new-dtags -L{libevdev_path}/lib -L{mtdev_path}/lib -L{systemd_path}/lib -Wl,-rpath,{libevdev_path}/lib -Wl,-rpath,{mtdev_path}/lib -Wl,-rpath-link,{systemd_path}/lib\"
            export LD_LIBRARY_PATH=\"{libevdev_path}/lib:{mtdev_path}/lib:{systemd_path}/lib\"
            pushd ./source/{name}/{name}-{version}
            meson setup build --prefix=\"$VORPAL_OUTPUT\" --libdir=lib --buildtype=release \
                -Dlibwacom=false -Ddebug-gui=false -Dtests=false -Ddocumentation=false \
                -Dinstall-tests=false -Dzshcompletiondir=no
            ninja -C build
            meson install -C build --no-rebuild
            test -f \"$VORPAL_OUTPUT/lib/pkgconfig/libinput.pc\"",
        };
        let steps = vec![
            step::shell(
                context,
                &[
                    tools.meson,
                    tools.ninja,
                    tools.pkg_config,
                    tools.cpython,
                    libevdev,
                    mtdev,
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
