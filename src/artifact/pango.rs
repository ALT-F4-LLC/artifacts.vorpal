use crate::artifact::{
    cairo::Cairo,
    fontconfig::Fontconfig,
    freetype::Freetype,
    fribidi::Fribidi,
    glib::Glib,
    harfbuzz::Harfbuzz,
    libpng::Libpng,
    meson_tools::{build_expat, build_libffi, BaseBuildTools},
    pcre2::Pcre2,
    pixman::Pixman,
};
use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{get_env_key, step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Pango<'a> {
    cairo: Option<&'a str>,
    expat: Option<&'a str>,
    fontconfig: Option<&'a str>,
    freetype: Option<&'a str>,
    fribidi: Option<&'a str>,
    glib: Option<&'a str>,
    harfbuzz: Option<&'a str>,
    libffi: Option<&'a str>,
    libpng: Option<&'a str>,
    pcre2: Option<&'a str>,
    pixman: Option<&'a str>,
}

impl<'a> Pango<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_cairo(mut self, digest: &'a str) -> Self {
        self.cairo = Some(digest);
        self
    }

    pub fn with_expat(mut self, digest: &'a str) -> Self {
        self.expat = Some(digest);
        self
    }

    pub fn with_fontconfig(mut self, digest: &'a str) -> Self {
        self.fontconfig = Some(digest);
        self
    }

    pub fn with_freetype(mut self, digest: &'a str) -> Self {
        self.freetype = Some(digest);
        self
    }

    pub fn with_fribidi(mut self, digest: &'a str) -> Self {
        self.fribidi = Some(digest);
        self
    }

    pub fn with_glib(mut self, digest: &'a str) -> Self {
        self.glib = Some(digest);
        self
    }

    pub fn with_harfbuzz(mut self, digest: &'a str) -> Self {
        self.harfbuzz = Some(digest);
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

    pub fn with_pixman(mut self, digest: &'a str) -> Self {
        self.pixman = Some(digest);
        self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let tools = BaseBuildTools::build(context).await?;
        let expat = match self.expat {
            Some(digest) => digest.to_string(),
            None => build_expat(context).await?,
        };
        let libffi = match self.libffi {
            Some(digest) => digest.to_string(),
            None => build_libffi(context).await?,
        };
        let pcre2 = match self.pcre2 {
            Some(digest) => digest.to_string(),
            None => Pcre2::new().build(context).await?,
        };
        let libpng = match self.libpng {
            Some(digest) => digest.to_string(),
            None => Libpng::new().build(context).await?,
        };
        let pixman = match self.pixman {
            Some(digest) => digest.to_string(),
            None => Pixman::new().build(context).await?,
        };
        let freetype = match self.freetype {
            Some(digest) => digest.to_string(),
            None => Freetype::new().with_libpng(&libpng).build(context).await?,
        };
        let fontconfig = match self.fontconfig {
            Some(digest) => digest.to_string(),
            None => {
                Fontconfig::new()
                    .with_expat(&expat)
                    .with_libpng(&libpng)
                    .with_freetype(&freetype)
                    .build(context)
                    .await?
            }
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
        let fribidi = match self.fribidi {
            Some(digest) => digest.to_string(),
            None => Fribidi::new().build(context).await?,
        };
        let harfbuzz = match self.harfbuzz {
            Some(digest) => digest.to_string(),
            None => {
                Harfbuzz::new()
                    .with_libpng(&libpng)
                    .with_libffi(&libffi)
                    .with_pcre2(&pcre2)
                    .with_freetype(&freetype)
                    .with_glib(&glib)
                    .build(context)
                    .await?
            }
        };
        let cairo = match self.cairo {
            Some(digest) => digest.to_string(),
            None => {
                Cairo::new()
                    .with_expat(&expat)
                    .with_libffi(&libffi)
                    .with_pcre2(&pcre2)
                    .with_libpng(&libpng)
                    .with_pixman(&pixman)
                    .with_freetype(&freetype)
                    .with_fontconfig(&fontconfig)
                    .with_glib(&glib)
                    .build(context)
                    .await?
            }
        };
        let name = "pango";
        let version = "1.56.3";
        let path = format!("https://download.gnome.org/sources/pango/1.56/{name}-{version}.tar.xz");
        let source = ArtifactSource::new(name, &path).build();
        let meson_path = get_env_key(&tools.meson);
        let ninja_path = get_env_key(&tools.ninja);
        let pkg_config_path = get_env_key(&tools.pkg_config);
        let cpython_path = get_env_key(&tools.cpython);
        let expat_path = get_env_key(&expat);
        let libffi_path = get_env_key(&libffi);
        let pcre2_path = get_env_key(&pcre2);
        let libpng_path = get_env_key(&libpng);
        let pixman_path = get_env_key(&pixman);
        let freetype_path = get_env_key(&freetype);
        let fontconfig_path = get_env_key(&fontconfig);
        let glib_path = get_env_key(&glib);
        let fribidi_path = get_env_key(&fribidi);
        let harfbuzz_path = get_env_key(&harfbuzz);
        let cairo_path = get_env_key(&cairo);
        let script = formatdoc! {"
            mkdir -p \"$VORPAL_OUTPUT\"
            export PATH=\"{meson_path}/bin:{ninja_path}/bin:{pkg_config_path}/bin:{cpython_path}/bin:$PATH\"
            export PKG_CONFIG_PATH=\"{expat_path}/lib/pkgconfig:{libffi_path}/lib/pkgconfig:{pcre2_path}/lib/pkgconfig:{libpng_path}/lib/pkgconfig:{pixman_path}/lib/pkgconfig:{freetype_path}/lib/pkgconfig:{fontconfig_path}/lib/pkgconfig:{glib_path}/lib/pkgconfig:{fribidi_path}/lib/pkgconfig:{harfbuzz_path}/lib/pkgconfig:{cairo_path}/lib/pkgconfig:/usr/lib/pkgconfig\"
            export CFLAGS=\"-I{freetype_path}/include -I{fontconfig_path}/include -I{glib_path}/include -I{fribidi_path}/include -I{harfbuzz_path}/include -I{cairo_path}/include\"
            export LDFLAGS=\"-Wl,--disable-new-dtags -L{expat_path}/lib -L{libffi_path}/lib -L{pcre2_path}/lib -L{libpng_path}/lib -L{pixman_path}/lib -L{freetype_path}/lib -L{fontconfig_path}/lib -L{glib_path}/lib -L{fribidi_path}/lib -L{harfbuzz_path}/lib -L{cairo_path}/lib -Wl,-rpath,$VORPAL_OUTPUT/lib -Wl,-rpath,{expat_path}/lib -Wl,-rpath,{libffi_path}/lib -Wl,-rpath,{pcre2_path}/lib -Wl,-rpath,{libpng_path}/lib -Wl,-rpath,{pixman_path}/lib -Wl,-rpath,{freetype_path}/lib -Wl,-rpath,{fontconfig_path}/lib -Wl,-rpath,{glib_path}/lib -Wl,-rpath,{fribidi_path}/lib -Wl,-rpath,{harfbuzz_path}/lib -Wl,-rpath,{cairo_path}/lib\"
            export LD_LIBRARY_PATH=\"{expat_path}/lib:{libffi_path}/lib:{pcre2_path}/lib:{libpng_path}/lib:{pixman_path}/lib:{freetype_path}/lib:{fontconfig_path}/lib:{glib_path}/lib:{fribidi_path}/lib:{harfbuzz_path}/lib:{cairo_path}/lib\"
            pushd ./source/{name}/{name}-{version}
            meson setup build --prefix=\"$VORPAL_OUTPUT\" --libdir=lib --buildtype=release \
                -Dintrospection=disabled -Ddocumentation=false -Dbuild-testsuite=false \
                -Dbuild-examples=false -Dxft=disabled -Dcairo=enabled -Dfreetype=enabled \
                -Dfontconfig=enabled
            ninja -C build
            meson install -C build --no-rebuild
            test -f \"$VORPAL_OUTPUT/lib/pkgconfig/pangocairo.pc\"",
        };
        let steps = vec![
            step::shell(
                context,
                &[
                    tools.meson,
                    tools.ninja,
                    tools.pkg_config,
                    tools.cpython,
                    expat,
                    libffi,
                    pcre2,
                    libpng,
                    pixman,
                    freetype,
                    fontconfig,
                    glib,
                    fribidi,
                    harfbuzz,
                    cairo,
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
