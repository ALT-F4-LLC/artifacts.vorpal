use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Pcre2;

impl Pcre2 {
    pub fn new() -> Self {
        Self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let name = "pcre2";
        let version = "10.45";
        let path = format!(
            "https://github.com/PCRE2Project/pcre2/releases/download/{name}-{version}/{name}-{version}.tar.bz2"
        );
        let source = ArtifactSource::new(name, &path).build();
        let script = formatdoc! {"
            mkdir -p \"$VORPAL_OUTPUT\"
            export LDFLAGS=\"-Wl,--disable-new-dtags\"
            pushd ./source/{name}/{name}-{version}
            ./configure \
                --prefix=\"$VORPAL_OUTPUT\" \
                --libdir=\"$VORPAL_OUTPUT/lib\" \
                --disable-static \
                --enable-pcre2-16 \
                --enable-pcre2-32 \
                --enable-jit
            make -j$(nproc)
            make install
            test -f \"$VORPAL_OUTPUT/lib/pkgconfig/libpcre2-8.pc\"",
        };
        let steps = vec![step::shell(context, &[], &[], script, &[]).await?];

        Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
            .with_aliases(vec![format!("{name}:{version}")])
            .with_sources(vec![source])
            .build(context)
            .await
    }
}
