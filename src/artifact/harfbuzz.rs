use crate::artifact::{
    freetype::Freetype,
    glib::Glib,
    libpng::Libpng,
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
pub struct Harfbuzz<'a> {
    freetype: Option<&'a str>,
    glib: Option<&'a str>,
    libffi: Option<&'a str>,
    libpng: Option<&'a str>,
    pcre2: Option<&'a str>,
}

impl<'a> Harfbuzz<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_freetype(mut self, digest: &'a str) -> Self {
        self.freetype = Some(digest);
        self
    }

    pub fn with_glib(mut self, digest: &'a str) -> Self {
        self.glib = Some(digest);
        self
    }

    pub fn with_libffi(mut self, digest: &'a str) -> Self {
        self.libffi = Some(digest);
        self
    }

    pub fn with_libpng(mut self, digest: &'a str) -> Self {
        self.libpng = Some(digest);
        self
    }

    pub fn with_pcre2(mut self, digest: &'a str) -> Self {
        self.pcre2 = Some(digest);
        self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let tools = BaseBuildTools::build(context).await?;
        let libpng = match self.libpng {
            Some(digest) => digest.to_string(),
            None => Libpng::new().build(context).await?,
        };
        let libffi = match self.libffi {
            Some(digest) => digest.to_string(),
            None => build_libffi(context).await?,
        };
        let pcre2 = match self.pcre2 {
            Some(digest) => digest.to_string(),
            None => Pcre2::new().build(context).await?,
        };
        let freetype = match self.freetype {
            Some(digest) => digest.to_string(),
            None => Freetype::new().with_libpng(&libpng).build(context).await?,
        };
        let glib = match self.glib {
            Some(digest) => digest.to_string(),
            None => {
                Glib::new()
                    .with_libffi(&libffi)
                    .with_pcre2(&pcre2)
                    .build(context)
                    .await?
            }
        };
        let name = "harfbuzz";
        let version = "11.0.1";
        let path = format!(
            "https://github.com/harfbuzz/harfbuzz/releases/download/{version}/{name}-{version}.tar.xz"
        );
        let source = ArtifactSource::new(name, &path).build();
        let meson_path = get_env_key(&tools.meson);
        let ninja_path = get_env_key(&tools.ninja);
        let pkg_config_path = get_env_key(&tools.pkg_config);
        let cpython_path = get_env_key(&tools.cpython);
        let libpng_path = get_env_key(&libpng);
        let libffi_path = get_env_key(&libffi);
        let pcre2_path = get_env_key(&pcre2);
        let freetype_path = get_env_key(&freetype);
        let glib_path = get_env_key(&glib);
        let script = formatdoc! {"
            mkdir -p \"$VORPAL_OUTPUT\"
            export PATH=\"{meson_path}/bin:{ninja_path}/bin:{pkg_config_path}/bin:{cpython_path}/bin:$PATH\"
            export PKG_CONFIG_PATH=\"{freetype_path}/lib/pkgconfig:{glib_path}/lib/pkgconfig:{libpng_path}/lib/pkgconfig:{libffi_path}/lib/pkgconfig:{pcre2_path}/lib/pkgconfig:/usr/lib/pkgconfig\"
            export CFLAGS=\"-I{freetype_path}/include -I{glib_path}/include\"
            export CXXFLAGS=\"$CFLAGS\"
            export LDFLAGS=\"-Wl,--disable-new-dtags -L{freetype_path}/lib -L{glib_path}/lib -L{libpng_path}/lib -L{libffi_path}/lib -L{pcre2_path}/lib -Wl,-rpath,{freetype_path}/lib -Wl,-rpath,{glib_path}/lib -Wl,-rpath,{libpng_path}/lib -Wl,-rpath,{libffi_path}/lib -Wl,-rpath,{pcre2_path}/lib\"
            export LD_LIBRARY_PATH=\"{freetype_path}/lib:{glib_path}/lib:{libpng_path}/lib:{libffi_path}/lib:{pcre2_path}/lib\"
            pushd ./source/{name}/{name}-{version}
            meson setup build --prefix=\"$VORPAL_OUTPUT\" --libdir=lib --buildtype=release \
                -Dglib=enabled -Dfreetype=enabled -Dcairo=disabled -Dicu=disabled \
                -Dtests=disabled -Ddocs=disabled -Dutilities=disabled -Dintrospection=disabled
            ninja -C build
            meson install -C build --no-rebuild
            test -f \"$VORPAL_OUTPUT/lib/pkgconfig/harfbuzz.pc\"",
        };
        let steps = vec![
            step::shell(
                context,
                &[
                    tools.meson,
                    tools.ninja,
                    tools.pkg_config,
                    tools.cpython,
                    libpng,
                    libffi,
                    pcre2,
                    freetype,
                    glib,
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
