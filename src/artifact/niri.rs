use crate::artifact::{
    cairo::Cairo,
    fontconfig::Fontconfig,
    freetype::Freetype,
    fribidi::Fribidi,
    glib::Glib,
    harfbuzz::Harfbuzz,
    libdisplay_info::LibdisplayInfo,
    libevdev::Libevdev,
    libinput::Libinput,
    libpng::Libpng,
    libxkbcommon::Libxkbcommon,
    meson_tools::{
        build_expat, build_flex, build_gperf, build_jinja2, build_libcap, build_libdrm,
        build_libffi, build_mako, build_mesa_stubs, build_systemd_libs, build_wayland,
        build_wayland_protocols, BaseBuildTools,
    },
    mtdev::Mtdev,
    pango::Pango,
    pcre2::Pcre2,
    pixman::Pixman,
    seatd::Seatd,
    xkeyboard_config::XkeyboardConfig,
};
use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{
        get_env_key, rust_toolchain, rust_toolchain::RustToolchain, step, Artifact, ArtifactSource,
    },
    context::ConfigContext,
};

#[derive(Default)]
pub struct Niri;

impl Niri {
    pub fn new() -> Self {
        Self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let tools = BaseBuildTools::build(context).await?;
        let rust_toolchain = RustToolchain::new().build(context).await?;
        let rust_target = rust_toolchain::target(context.get_system())?;
        let rust_version = rust_toolchain::version();
        let rust_toolchain_name = format!("{rust_version}-{rust_target}");

        let gperf = build_gperf(context).await?;
        let flex = build_flex(context).await?;
        let jinja2 = build_jinja2(context).await?;
        let mako = build_mako(context).await?;
        let libcap = build_libcap(context).await?;
        let expat = build_expat(context).await?;
        let libffi = build_libffi(context).await?;
        let libdrm = build_libdrm(
            context,
            &tools.cpython,
            &tools.meson,
            &tools.ninja,
            &tools.pkg_config,
        )
        .await?;
        let wayland = build_wayland(
            context,
            &tools.cpython,
            &tools.meson,
            &tools.ninja,
            &tools.pkg_config,
            &expat,
            &libffi,
        )
        .await?;
        let wayland_protocols = build_wayland_protocols(
            context,
            &tools.cpython,
            &tools.meson,
            &tools.ninja,
            &tools.pkg_config,
            &expat,
            &wayland,
        )
        .await?;
        let systemd_libs = build_systemd_libs(
            context,
            &tools.cpython,
            &tools.meson,
            &tools.ninja,
            &tools.pkg_config,
            &gperf,
            &jinja2,
            &libcap,
        )
        .await?;
        let mesa_stubs = build_mesa_stubs(
            context,
            &tools.cpython,
            &tools.meson,
            &tools.ninja,
            &tools.pkg_config,
            &flex,
            &mako,
            &expat,
            &libffi,
            &libdrm,
            &wayland,
            &wayland_protocols,
        )
        .await?;

        let pcre2 = Pcre2::new().build(context).await?;
        let libpng = Libpng::new().build(context).await?;
        let libevdev = Libevdev::new().build(context).await?;
        let mtdev = Mtdev::new().build(context).await?;
        let pixman = Pixman::new().build(context).await?;
        let fribidi = Fribidi::new().build(context).await?;
        let libdisplay_info = LibdisplayInfo::new().build(context).await?;
        let xkeyboard_config = XkeyboardConfig::new().build(context).await?;
        let libxkbcommon = Libxkbcommon::new()
            .with_xkeyboard_config(&xkeyboard_config)
            .build(context)
            .await?;
        let seatd = Seatd::new()
            .with_systemd_libs(&systemd_libs)
            .build(context)
            .await?;
        let libinput = Libinput::new()
            .with_libevdev(&libevdev)
            .with_mtdev(&mtdev)
            .with_systemd_libs(&systemd_libs)
            .build(context)
            .await?;
        let glib = Glib::new()
            .with_libffi(&libffi)
            .with_pcre2(&pcre2)
            .build(context)
            .await?;
        let freetype = Freetype::new().with_libpng(&libpng).build(context).await?;
        let fontconfig = Fontconfig::new()
            .with_expat(&expat)
            .with_libpng(&libpng)
            .with_freetype(&freetype)
            .build(context)
            .await?;
        let harfbuzz = Harfbuzz::new()
            .with_libpng(&libpng)
            .with_libffi(&libffi)
            .with_pcre2(&pcre2)
            .with_freetype(&freetype)
            .with_glib(&glib)
            .build(context)
            .await?;
        let cairo = Cairo::new()
            .with_expat(&expat)
            .with_libffi(&libffi)
            .with_pcre2(&pcre2)
            .with_fontconfig(&fontconfig)
            .with_freetype(&freetype)
            .with_glib(&glib)
            .with_libpng(&libpng)
            .with_pixman(&pixman)
            .build(context)
            .await?;
        let pango = Pango::new()
            .with_expat(&expat)
            .with_libffi(&libffi)
            .with_pcre2(&pcre2)
            .with_libpng(&libpng)
            .with_pixman(&pixman)
            .with_cairo(&cairo)
            .with_fontconfig(&fontconfig)
            .with_freetype(&freetype)
            .with_fribidi(&fribidi)
            .with_glib(&glib)
            .with_harfbuzz(&harfbuzz)
            .build(context)
            .await?;

        let name = "niri";
        let version = "26.04";
        let src_url = format!("https://github.com/YaLTeR/niri/archive/refs/tags/v{version}.tar.gz");
        let vendor_url = format!(
            "https://github.com/YaLTeR/niri/releases/download/v{version}/niri-{version}-vendored-dependencies.tar.xz"
        );
        let src = ArtifactSource::new(name, &src_url).build();
        let vendor = ArtifactSource::new("niri-vendor", &vendor_url).build();

        let rust_path = get_env_key(&rust_toolchain);
        let pkg_config_path = get_env_key(&tools.pkg_config);

        // User-level libraries baked into RPATH; OS-level GPU/seat libs (Mesa/libgbm/libEGL/
        // libdrm/libwayland/libudev/libsystemd) come from `/run/opengl-driver/lib` and `/usr/lib`.
        let rpath_libs: Vec<String> = [
            &seatd,
            &libinput,
            &libevdev,
            &mtdev,
            &libxkbcommon,
            &libdisplay_info,
            &pixman,
            &cairo,
            &pango,
            &glib,
            &harfbuzz,
            &fribidi,
            &freetype,
            &fontconfig,
            &libpng,
            &expat,
            &libffi,
            &pcre2,
        ]
        .iter()
        .map(|d| format!("{}/lib", get_env_key(d)))
        .collect();

        let rpath_arg = format!("/run/opengl-driver/lib:{}", rpath_libs.join(":"));

        let pc_dirs: Vec<String> = [
            &seatd,
            &libinput,
            &libevdev,
            &mtdev,
            &libxkbcommon,
            &libdisplay_info,
            &pixman,
            &cairo,
            &pango,
            &glib,
            &harfbuzz,
            &fribidi,
            &freetype,
            &fontconfig,
            &libpng,
            &expat,
            &libffi,
            &pcre2,
            &wayland,
            &libdrm,
            &systemd_libs,
            &mesa_stubs,
        ]
        .iter()
        .map(|d| format!("{}/lib/pkgconfig", get_env_key(d)))
        .collect();
        let pkg_config_search = format!("{}:/usr/lib/pkgconfig", pc_dirs.join(":"));

        let lib_dirs: Vec<String> = [
            &seatd,
            &libinput,
            &libevdev,
            &mtdev,
            &libxkbcommon,
            &libdisplay_info,
            &pixman,
            &cairo,
            &pango,
            &glib,
            &harfbuzz,
            &fribidi,
            &freetype,
            &fontconfig,
            &libpng,
            &expat,
            &libffi,
            &pcre2,
            &wayland,
            &libdrm,
            &systemd_libs,
            &mesa_stubs,
        ]
        .iter()
        .map(|d| format!("{}/lib", get_env_key(d)))
        .collect();
        let library_path = lib_dirs.join(":");

        let script = formatdoc! {"
            mkdir -p \"$VORPAL_OUTPUT/bin\"
            export PATH=\"{rust_path}/toolchains/{rust_toolchain_name}/bin:{pkg_config_path}/bin:$PATH\"
            export RUSTUP_HOME=\"{rust_path}\"
            export RUSTUP_TOOLCHAIN=\"{rust_toolchain_name}\"
            export PKG_CONFIG_PATH=\"{pkg_config_search}\"
            export LIBRARY_PATH=\"{library_path}\"
            export LD_LIBRARY_PATH=\"{library_path}\"
            export RUSTFLAGS=\"-C link-arg=-Wl,--disable-new-dtags -C link-arg=-Wl,-rpath,{rpath_arg}\"

            VENDOR_DIR=$(find \"$PWD/source/niri-vendor\" -maxdepth 3 -type d -name vendor | head -n 1)
            if [ -z \"$VENDOR_DIR\" ]; then
                VENDOR_DIR=\"$PWD/source/niri-vendor\"
            fi

            pushd ./source/{name}/niri-{version}
            mkdir -p .cargo
            cat > .cargo/config.toml <<EOF
            [source.crates-io]
            replace-with = \"vendored-sources\"

            [source.\"git+https://github.com/Smithay/smithay.git?rev=ff5fa7df392cecfba049ffed55cdaa4e98a8e7ef\"]
            git = \"https://github.com/Smithay/smithay.git\"
            rev = \"ff5fa7df392cecfba049ffed55cdaa4e98a8e7ef\"
            replace-with = \"vendored-sources\"

            [source.vendored-sources]
            directory = \"$VENDOR_DIR\"
            EOF

            cargo --offline build --release --no-default-features --features dbus,systemd
            cp target/release/niri \"$VORPAL_OUTPUT/bin/niri\"
            chmod +x \"$VORPAL_OUTPUT/bin/niri\"
            if [ -f resources/niri-session ]; then
                cp resources/niri-session \"$VORPAL_OUTPUT/bin/niri-session\"
                chmod +x \"$VORPAL_OUTPUT/bin/niri-session\"
            fi
            test -x \"$VORPAL_OUTPUT/bin/niri\"",
        };

        let step_artifacts = vec![
            rust_toolchain,
            tools.pkg_config,
            seatd,
            libinput,
            libevdev,
            mtdev,
            libxkbcommon,
            xkeyboard_config,
            libdisplay_info,
            pixman,
            cairo,
            pango,
            glib,
            harfbuzz,
            fribidi,
            freetype,
            fontconfig,
            libpng,
            expat,
            libffi,
            pcre2,
            wayland,
            libdrm,
            systemd_libs,
            mesa_stubs,
        ];
        let steps = vec![step::shell(context, &step_artifacts, &[], script, &[]).await?];

        Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
            .with_aliases(vec![format!("{name}:{version}")])
            .with_sources(vec![src, vendor])
            .build(context)
            .await
    }
}
