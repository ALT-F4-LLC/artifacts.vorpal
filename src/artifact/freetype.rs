use crate::artifact::{libpng::Libpng, meson_tools::BaseBuildTools};
use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{get_env_key, step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Freetype<'a> {
    libpng: Option<&'a str>,
}

impl<'a> Freetype<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_libpng(mut self, digest: &'a str) -> Self {
        self.libpng = Some(digest);
        self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let tools = BaseBuildTools::build(context).await?;
        let libpng = match self.libpng {
            Some(digest) => digest.to_string(),
            None => Libpng::new().build(context).await?,
        };
        let name = "freetype";
        let version = "2.13.3";
        let path =
            format!("https://download.savannah.gnu.org/releases/freetype/{name}-{version}.tar.xz");
        let source = ArtifactSource::new(name, &path).build();
        let meson_path = get_env_key(&tools.meson);
        let ninja_path = get_env_key(&tools.ninja);
        let pkg_config_path = get_env_key(&tools.pkg_config);
        let cpython_path = get_env_key(&tools.cpython);
        let libpng_path = get_env_key(&libpng);
        let script = formatdoc! {"
            mkdir -p \"$VORPAL_OUTPUT\"
            export PATH=\"{meson_path}/bin:{ninja_path}/bin:{pkg_config_path}/bin:{cpython_path}/bin:$PATH\"
            export PKG_CONFIG_PATH=\"{libpng_path}/lib/pkgconfig:/usr/lib/pkgconfig\"
            export CFLAGS=\"-I{libpng_path}/include\"
            export LDFLAGS=\"-Wl,--disable-new-dtags -L{libpng_path}/lib -Wl,-rpath,{libpng_path}/lib\"
            export LD_LIBRARY_PATH=\"{libpng_path}/lib\"
            pushd ./source/{name}/{name}-{version}
            meson setup build --prefix=\"$VORPAL_OUTPUT\" --libdir=lib --buildtype=release \
                -Dzlib=system -Dpng=enabled -Dbzip2=disabled -Dbrotli=disabled -Dharfbuzz=disabled
            ninja -C build
            meson install -C build --no-rebuild
            test -f \"$VORPAL_OUTPUT/lib/pkgconfig/freetype2.pc\"",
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
