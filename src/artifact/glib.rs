use crate::artifact::{
    meson_tools::{build_libffi, BaseBuildTools},
    pcre2::Pcre2,
};
use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{get_env_key, step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Glib<'a> {
    libffi: Option<&'a str>,
    pcre2: Option<&'a str>,
}

impl<'a> Glib<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_libffi(mut self, digest: &'a str) -> Self {
        self.libffi = Some(digest);
        self
    }

    pub fn with_pcre2(mut self, digest: &'a str) -> Self {
        self.pcre2 = Some(digest);
        self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let tools = BaseBuildTools::build(context).await?;
        let libffi = match self.libffi {
            Some(digest) => digest.to_string(),
            None => build_libffi(context).await?,
        };
        let pcre2 = match self.pcre2 {
            Some(digest) => digest.to_string(),
            None => Pcre2::new().build(context).await?,
        };
        let name = "glib";
        let version = "2.84.2";
        let path = format!("https://download.gnome.org/sources/glib/2.84/{name}-{version}.tar.xz");
        let source = ArtifactSource::new(name, &path).build();
        let meson_path = get_env_key(&tools.meson);
        let ninja_path = get_env_key(&tools.ninja);
        let pkg_config_path = get_env_key(&tools.pkg_config);
        let cpython_path = get_env_key(&tools.cpython);
        let libffi_path = get_env_key(&libffi);
        let pcre2_path = get_env_key(&pcre2);
        let script = formatdoc! {"
            mkdir -p \"$VORPAL_OUTPUT\"
            export PATH=\"{meson_path}/bin:{ninja_path}/bin:{pkg_config_path}/bin:{cpython_path}/bin:$PATH\"
            export PKG_CONFIG_PATH=\"{libffi_path}/lib/pkgconfig:{pcre2_path}/lib/pkgconfig:/usr/lib/pkgconfig\"
            export CFLAGS=\"-I{libffi_path}/include -I{pcre2_path}/include\"
            export LDFLAGS=\"-Wl,--disable-new-dtags -L{libffi_path}/lib -L{pcre2_path}/lib -Wl,-rpath,$VORPAL_OUTPUT/lib -Wl,-rpath,{libffi_path}/lib -Wl,-rpath,{pcre2_path}/lib\"
            export LD_LIBRARY_PATH=\"{libffi_path}/lib:{pcre2_path}/lib\"
            pushd ./source/{name}/{name}-{version}
            meson setup build --prefix=\"$VORPAL_OUTPUT\" --libdir=lib --buildtype=release \
                -Dtests=false -Dman-pages=disabled -Dintrospection=disabled \
                -Dlibmount=disabled -Dselinux=disabled -Dnls=disabled \
                -Dsysprof=disabled -Ddtrace=disabled -Dsystemtap=disabled
            ninja -C build
            meson install -C build --no-rebuild
            test -f \"$VORPAL_OUTPUT/lib/pkgconfig/glib-2.0.pc\"",
        };
        let steps = vec![
            step::shell(
                context,
                &[
                    tools.meson,
                    tools.ninja,
                    tools.pkg_config,
                    tools.cpython,
                    libffi,
                    pcre2,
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
