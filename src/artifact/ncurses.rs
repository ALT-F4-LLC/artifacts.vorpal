use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Darwin, Aarch64Linux, X8664Darwin, X8664Linux},
    artifact::{step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Ncurses;

impl Ncurses {
    pub fn new() -> Self {
        Self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let name = "ncurses";
        let version = "6.5-20250809";

        let source_path = format!("https://sdk.vorpal.build/source/ncurses-{version}.tar.gz");
        let source = ArtifactSource::new(name, &source_path).build();

        let step_script = formatdoc! {"
            mkdir -pv \"$VORPAL_OUTPUT\"
            pushd ./source/{name}/{name}-{version}
            # Bake an rpath into the shared libraries so transitive consumers
            # (e.g. libtinfow's own dependencies) resolve without LD_LIBRARY_PATH.
            export LDFLAGS=\"-Wl,-rpath,$VORPAL_OUTPUT/lib\"
            ./configure \
                --enable-pc-files \
                --prefix=\"$VORPAL_OUTPUT\" \
                --with-pkg-config-libdir=\"$VORPAL_OUTPUT/lib/pkgconfig\" \
                --with-shared \
                --with-termlib
            make
            make install",
        };

        let steps = vec![step::shell(context, &[], &[], step_script, &[]).await?];
        let systems = vec![Aarch64Darwin, Aarch64Linux, X8664Darwin, X8664Linux];

        Artifact::new(name, steps, systems)
            .with_aliases(vec![format!("{name}:{version}")])
            .with_sources(vec![source])
            .build(context)
            .await
    }
}
