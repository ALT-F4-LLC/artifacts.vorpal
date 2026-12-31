use crate::artifact::{libassuan, libgpg_error};
use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Darwin, Aarch64Linux, X8664Darwin, X8664Linux},
    artifact::{get_env_key, step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Pinentry<'a> {
    libassuan: Option<&'a str>,
    libgpg_error: Option<&'a str>,
}

impl<'a> Pinentry<'a> {
    pub fn new() -> Self {
        Self {
            libassuan: None,
            libgpg_error: None,
        }
    }

    pub fn with_libassuan(mut self, libassuan: &'a str) -> Self {
        self.libassuan = Some(libassuan);
        self
    }

    pub fn with_libgpg_error(mut self, libgpg_error: &'a str) -> Self {
        self.libgpg_error = Some(libgpg_error);
        self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let libgpg_error = match self.libgpg_error {
            Some(val) => val,
            None => &libgpg_error::LibgpgError::new().build(context).await?,
        };

        let libassuan = match self.libassuan {
            Some(val) => val,
            None => {
                &libassuan::Libassuan::new()
                    .with_libgpg_error(libgpg_error)
                    .build(context)
                    .await?
            }
        };

        let name = "pinentry";
        let version = "1.3.3";

        let source_path = format!("https://gnupg.org/ftp/gcrypt/pinentry/{name}-{version}.tar.bz2");
        let source = ArtifactSource::new(name, &source_path).build();

        let libassuan_path = get_env_key(libassuan);
        let libgpg_error_path = get_env_key(libgpg_error);

        let step_script = formatdoc! {"
            mkdir -pv \"$VORPAL_OUTPUT\"
            pushd ./source/{name}/{name}-{version}
            export CPPFLAGS=\"-I{libassuan_path}/include -I{libgpg_error_path}/include\"
            export LDFLAGS=\"-L{libassuan_path}/lib -L{libgpg_error_path}/lib -Wl,-rpath,{libassuan_path}/lib -Wl,-rpath,{libgpg_error_path}/lib\"
            export PKG_CONFIG_PATH=\"{libassuan_path}/lib/pkgconfig:{libgpg_error_path}/lib/pkgconfig\"
            ./configure \
                --prefix=\"$VORPAL_OUTPUT\" \
                --enable-pinentry-tty \
                --disable-pinentry-curses \
                --disable-fallback-curses \
                --disable-pinentry-emacs \
                --disable-inside-emacs \
                --disable-pinentry-efl \
                --disable-pinentry-gtk2 \
                --disable-pinentry-gnome3 \
                --disable-pinentry-qt5 \
                --disable-pinentry-qt \
                --disable-pinentry-qt4 \
                --disable-pinentry-tqt \
                --disable-pinentry-fltk \
                --disable-libsecret
            make
            make install",
        };

        let dependencies = [libassuan.to_string(), libgpg_error.to_string()];

        let steps = vec![step::shell(context, &dependencies, &[], step_script, &[]).await?];

        let systems = vec![Aarch64Darwin, Aarch64Linux, X8664Darwin, X8664Linux];

        Artifact::new(name, steps, systems)
            .with_aliases(vec![format!("{name}:{version}")])
            .with_sources(vec![source])
            .build(context)
            .await
    }
}
