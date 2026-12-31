use crate::artifact::ncurses::Ncurses;
use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Darwin, Aarch64Linux, X8664Darwin, X8664Linux},
    artifact::{get_env_key, step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Htop<'a> {
    ncurses: Option<&'a str>,
}

impl<'a> Htop<'a> {
    pub fn new() -> Self {
        Self { ncurses: None }
    }

    pub fn with_ncurses(mut self, ncurses: &'a str) -> Self {
        self.ncurses = Some(ncurses);
        self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let ncurses = match self.ncurses {
            Some(val) => val,
            None => &Ncurses::new().build(context).await?,
        };

        let name = "htop";
        let version = "3.5.3";

        let source_path = format!(
            "https://github.com/htop-dev/htop/releases/download/{version}/{name}-{version}.tar.xz"
        );

        let source = ArtifactSource::new(name, &source_path).build();

        let step_script = formatdoc! {"
            mkdir -pv \"$VORPAL_OUTPUT\"

            pushd ./source/{name}/{name}-{version}

            export PATH=\"{ncurses}/bin:$PATH\"
            export CPPFLAGS=\"-I{ncurses}/include -I{ncurses}/include/ncursesw\"
            export LDFLAGS=\"-L{ncurses}/lib -Wl,-rpath,{ncurses}/lib\"
            export PKG_CONFIG_PATH=\"{ncurses}/lib/pkgconfig\"

            ./configure --prefix=\"$VORPAL_OUTPUT\"

            make
            make install

            test -x \"$VORPAL_OUTPUT/bin/{name}\"",
            ncurses = get_env_key(ncurses),
        };

        let steps =
            vec![step::shell(context, &[ncurses.to_string()], &[], step_script, &[]).await?];
        let systems = vec![Aarch64Darwin, Aarch64Linux, X8664Darwin, X8664Linux];

        Artifact::new(name, steps, systems)
            .with_aliases(vec![format!("{name}:{version}")])
            .with_sources(vec![source])
            .build(context)
            .await
    }
}
