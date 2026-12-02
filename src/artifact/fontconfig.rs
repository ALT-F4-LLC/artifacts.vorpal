use crate::artifact::{
    freetype::Freetype,
    libpng::Libpng,
    meson_tools::{build_expat, build_gperf, BaseBuildTools},
};
use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{get_env_key, step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Fontconfig<'a> {
    expat: Option<&'a str>,
    freetype: Option<&'a str>,
    libpng: Option<&'a str>,
}

impl<'a> Fontconfig<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_expat(mut self, digest: &'a str) -> Self {
        self.expat = Some(digest);
        self
    }

    pub fn with_freetype(mut self, digest: &'a str) -> Self {
        self.freetype = Some(digest);
        self
    }

    pub fn with_libpng(mut self, digest: &'a str) -> Self {
        self.libpng = Some(digest);
        self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let tools = BaseBuildTools::build(context).await?;
        let gperf = build_gperf(context).await?;
        let expat = match self.expat {
            Some(digest) => digest.to_string(),
            None => build_expat(context).await?,
        };
        let libpng = match self.libpng {
            Some(digest) => digest.to_string(),
            None => Libpng::new().build(context).await?,
        };
        let freetype = match self.freetype {
            Some(digest) => digest.to_string(),
            None => Freetype::new().with_libpng(&libpng).build(context).await?,
        };
        let name = "fontconfig";
        let version = "2.16.0";
        let path = format!(
            "https://www.freedesktop.org/software/fontconfig/release/{name}-{version}.tar.xz"
        );
        let source = ArtifactSource::new(name, &path).build();
        let meson_path = get_env_key(&tools.meson);
        let ninja_path = get_env_key(&tools.ninja);
        let pkg_config_path = get_env_key(&tools.pkg_config);
        let cpython_path = get_env_key(&tools.cpython);
        let gperf_path = get_env_key(&gperf);
        let expat_path = get_env_key(&expat);
        let libpng_path = get_env_key(&libpng);
        let freetype_path = get_env_key(&freetype);
        let script = formatdoc! {"
            mkdir -p \"$VORPAL_OUTPUT\"
            export PATH=\"{meson_path}/bin:{ninja_path}/bin:{pkg_config_path}/bin:{gperf_path}/bin:{cpython_path}/bin:$PATH\"
            export PKG_CONFIG_PATH=\"{expat_path}/lib/pkgconfig:{freetype_path}/lib/pkgconfig:{libpng_path}/lib/pkgconfig:/usr/lib/pkgconfig\"
            export CFLAGS=\"-I{expat_path}/include -I{freetype_path}/include -I{libpng_path}/include\"
            export LDFLAGS=\"-Wl,--disable-new-dtags -L{expat_path}/lib -L{freetype_path}/lib -L{libpng_path}/lib -Wl,-rpath,{expat_path}/lib -Wl,-rpath,{freetype_path}/lib -Wl,-rpath,{libpng_path}/lib\"
            export LD_LIBRARY_PATH=\"{expat_path}/lib:{freetype_path}/lib:{libpng_path}/lib\"
            pushd ./source/{name}/{name}-{version}
            meson setup build --prefix=\"$VORPAL_OUTPUT\" --libdir=lib --buildtype=release \
                -Ddoc=disabled -Dtests=disabled -Dnls=disabled -Dtools=disabled -Dcache-build=disabled
            ninja -C build
            meson install -C build --no-rebuild
            test -f \"$VORPAL_OUTPUT/lib/pkgconfig/fontconfig.pc\"",
        };
        let steps = vec![
            step::shell(
                context,
                &[
                    tools.meson,
                    tools.ninja,
                    tools.pkg_config,
                    tools.cpython,
                    gperf,
                    expat,
                    libpng,
                    freetype,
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
