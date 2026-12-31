use crate::artifact::{
    fontconfig::Fontconfig,
    freetype::Freetype,
    libpng::Libpng,
    libxkbcommon::Libxkbcommon,
    meson_tools::{build_expat, build_libffi, build_wayland, BaseBuildTools},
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
pub struct Alacritty;

impl Alacritty {
    pub fn new() -> Self {
        Self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let tools = BaseBuildTools::build(context).await?;
        let rust_toolchain = RustToolchain::new().build(context).await?;
        let rust_target = rust_toolchain::target(context.get_system())?;
        let rust_version = rust_toolchain::version();
        let rust_toolchain_name = format!("{rust_version}-{rust_target}");

        let expat = build_expat(context).await?;
        let libffi = build_libffi(context).await?;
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
        let libpng = Libpng::new().build(context).await?;
        let freetype = Freetype::new().with_libpng(&libpng).build(context).await?;
        let fontconfig = Fontconfig::new()
            .with_expat(&expat)
            .with_libpng(&libpng)
            .with_freetype(&freetype)
            .build(context)
            .await?;
        let xkeyboard_config = XkeyboardConfig::new().build(context).await?;
        let libxkbcommon = Libxkbcommon::new()
            .with_xkeyboard_config(&xkeyboard_config)
            .build(context)
            .await?;

        let name = "alacritty";
        let version = "0.17.0";
        let src_url =
            format!("https://github.com/alacritty/alacritty/archive/refs/tags/v{version}.tar.gz");
        let src = ArtifactSource::new(name, &src_url).build();

        let rust_path = get_env_key(&rust_toolchain);
        let pkg_config_path = get_env_key(&tools.pkg_config);

        let rpath_libs: Vec<String> = [
            &fontconfig,
            &freetype,
            &libpng,
            &expat,
            &libxkbcommon,
            &libffi,
        ]
        .iter()
        .map(|d| format!("{}/lib", get_env_key(d)))
        .collect();
        let rpath_arg = format!("/run/opengl-driver/lib:{}", rpath_libs.join(":"));

        let pc_dirs: Vec<String> = [
            &fontconfig,
            &freetype,
            &libpng,
            &expat,
            &libxkbcommon,
            &wayland,
            &libffi,
        ]
        .iter()
        .map(|d| format!("{}/lib/pkgconfig", get_env_key(d)))
        .collect();
        let pkg_config_search = format!("{}:/usr/lib/pkgconfig", pc_dirs.join(":"));

        let lib_dirs: Vec<String> = [
            &fontconfig,
            &freetype,
            &libpng,
            &expat,
            &libxkbcommon,
            &wayland,
            &libffi,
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
            export CARGO_HOME=\"$PWD/.cargo-home\"
            export PKG_CONFIG_PATH=\"{pkg_config_search}\"
            export LIBRARY_PATH=\"{library_path}\"
            export LD_LIBRARY_PATH=\"{library_path}\"
            export RUSTFLAGS=\"-C link-arg=-Wl,--disable-new-dtags -C link-arg=-Wl,-rpath,{rpath_arg}\"

            pushd ./source/{name}/alacritty-{version}
            cargo build --release --manifest-path alacritty/Cargo.toml --no-default-features --features wayland
            cp target/release/alacritty \"$VORPAL_OUTPUT/bin/alacritty\"
            chmod +x \"$VORPAL_OUTPUT/bin/alacritty\"
            test -x \"$VORPAL_OUTPUT/bin/alacritty\"",
        };

        let step_artifacts = vec![
            rust_toolchain,
            tools.pkg_config,
            fontconfig,
            freetype,
            libpng,
            expat,
            libxkbcommon,
            xkeyboard_config,
            wayland,
            libffi,
        ];
        let steps = vec![step::shell(context, &step_artifacts, &[], script, &[]).await?];

        Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
            .with_aliases(vec![format!("{name}:{version}")])
            .with_sources(vec![src])
            .build(context)
            .await
    }
}
