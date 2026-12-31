use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{get_env_key, step, Artifact, ArtifactSource},
    context::ConfigContext,
};

pub async fn build_cpython(context: &mut ConfigContext) -> Result<String> {
    let name = "cpython";
    let version = "3.14.7";
    let source_target = match context.get_system() {
        Aarch64Linux => "aarch64-unknown-linux-gnu",
        X8664Linux => "x86_64-unknown-linux-gnu",
        _ => anyhow::bail!("unsupported system for cpython"),
    };
    let path = format!("https://sdk.vorpal.build/source/{name}-{version}-{source_target}.tar.gz");
    let source = ArtifactSource::new(name, &path).build();
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT\"
        cp -prf \"./source/{name}/python/.\" \"$VORPAL_OUTPUT/\"",
    };
    let steps = vec![step::shell(context, &[], &[], script, &[]).await?];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

pub async fn build_meson(context: &mut ConfigContext, cpython: &str) -> Result<String> {
    let name = "meson";
    let version = "1.9.1";
    let path = format!(
        "https://github.com/mesonbuild/meson/releases/download/{version}/{name}-{version}.tar.gz"
    );
    let source = ArtifactSource::new(name, &path).build();
    let cpython_path = get_env_key(cpython);
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT/lib/meson\" \"$VORPAL_OUTPUT/bin\"
        export PATH=\"{cpython_path}/bin:$PATH\"
        pushd ./source/{name}/{name}-{version}
        cp -a . \"$VORPAL_OUTPUT/lib/meson/\"
        cat > \"$VORPAL_OUTPUT/bin/meson\" <<'EOF'
        #!/bin/sh
        exec python3 \"$(dirname \"$(readlink -f \"$0\")\")/../lib/meson/meson.py\" \"$@\"
        EOF
        chmod +x \"$VORPAL_OUTPUT/bin/meson\"
        \"$VORPAL_OUTPUT/bin/meson\" --version",
    };
    let steps = vec![step::shell(context, &[cpython.to_string()], &[], script, &[]).await?];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

pub async fn build_ninja(context: &mut ConfigContext) -> Result<String> {
    let name = "ninja";
    let version = "1.13.1";
    let path = format!("https://github.com/ninja-build/ninja/archive/refs/tags/v{version}.tar.gz");
    let source = ArtifactSource::new(name, &path).build();
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT/bin\"
        pushd ./source/{name}/{name}-{version}
        python3 configure.py --bootstrap
        cp ninja \"$VORPAL_OUTPUT/bin/ninja\"
        chmod +x \"$VORPAL_OUTPUT/bin/ninja\"",
    };
    let steps = vec![step::shell(context, &[], &[], script, &[]).await?];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

pub async fn build_gperf(context: &mut ConfigContext) -> Result<String> {
    let name = "gperf";
    let version = "3.3";
    let path = format!("https://mirrors.kernel.org/gnu/{name}/{name}-{version}.tar.gz");
    let source = ArtifactSource::new(name, &path).build();
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT\"
        pushd ./source/{name}/{name}-{version}
        ./configure --prefix=\"$VORPAL_OUTPUT\"
        make -j$(nproc)
        make install",
    };
    let steps = vec![step::shell(context, &[], &[], script, &[]).await?];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

pub async fn build_flex(context: &mut ConfigContext) -> Result<String> {
    let name = "flex";
    let version = "2.6.4";
    let path = format!(
        "https://github.com/westes/flex/releases/download/v{version}/{name}-{version}.tar.gz"
    );
    let source = ArtifactSource::new(name, &path).build();
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT\"
        pushd ./source/{name}/{name}-{version}
        ./configure --prefix=\"$VORPAL_OUTPUT\"
        make -j$(nproc)
        make install",
    };
    let steps = vec![step::shell(context, &[], &[], script, &[]).await?];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

pub async fn build_jinja2(context: &mut ConfigContext) -> Result<String> {
    let name = "jinja2";
    let version = "3.1.6";
    let path =
        format!("https://files.pythonhosted.org/packages/source/j/jinja2/{name}-{version}.tar.gz");
    let markupsafe_path =
        "https://files.pythonhosted.org/packages/source/M/MarkupSafe/markupsafe-3.0.3.tar.gz";
    let source = ArtifactSource::new(name, &path).build();
    let markupsafe_source = ArtifactSource::new("markupsafe", markupsafe_path).build();
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT/lib/python/site-packages\"
        cp -a ./source/{name}/{name}-{version}/src/jinja2 \"$VORPAL_OUTPUT/lib/python/site-packages/\"
        cp -a ./source/markupsafe/markupsafe-3.0.3/src/markupsafe \"$VORPAL_OUTPUT/lib/python/site-packages/\"",
    };
    let steps = vec![step::shell(context, &[], &[], script, &[]).await?];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source, markupsafe_source])
        .build(context)
        .await
}

pub async fn build_mako(context: &mut ConfigContext) -> Result<String> {
    let name = "mako";
    let version = "1.3.10";
    let path =
        format!("https://files.pythonhosted.org/packages/source/M/Mako/{name}-{version}.tar.gz");
    let markupsafe_path =
        "https://files.pythonhosted.org/packages/source/M/MarkupSafe/markupsafe-3.0.3.tar.gz";
    let pyyaml_path = "https://files.pythonhosted.org/packages/source/p/pyyaml/pyyaml-6.0.2.tar.gz";
    let packaging_path =
        "https://files.pythonhosted.org/packages/source/p/packaging/packaging-24.2.tar.gz";
    let source = ArtifactSource::new(name, &path).build();
    let markupsafe_source = ArtifactSource::new("markupsafe", markupsafe_path).build();
    let pyyaml_source = ArtifactSource::new("pyyaml", pyyaml_path).build();
    let packaging_source = ArtifactSource::new("packaging", packaging_path).build();
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT/lib/python/site-packages\"
        cp -a ./source/{name}/{name}-{version}/mako \"$VORPAL_OUTPUT/lib/python/site-packages/\"
        cp -a ./source/markupsafe/markupsafe-3.0.3/src/markupsafe \"$VORPAL_OUTPUT/lib/python/site-packages/\"
        cp -a ./source/pyyaml/pyyaml-6.0.2/lib/yaml \"$VORPAL_OUTPUT/lib/python/site-packages/\"
        cp -a ./source/packaging/packaging-24.2/src/packaging \"$VORPAL_OUTPUT/lib/python/site-packages/\"",
    };
    let steps = vec![step::shell(context, &[], &[], script, &[]).await?];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![
            source,
            markupsafe_source,
            pyyaml_source,
            packaging_source,
        ])
        .build(context)
        .await
}

pub async fn build_libcap(context: &mut ConfigContext) -> Result<String> {
    let name = "libcap";
    let version = "2.76";
    let path = format!(
        "https://mirrors.edge.kernel.org/pub/linux/libs/security/linux-privs/libcap2/libcap-{version}.tar.xz"
    );
    let source = ArtifactSource::new(name, &path).build();
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT\"
        pushd ./source/{name}/libcap-{version}
        make prefix=\"$VORPAL_OUTPUT\" lib=lib GOLANG=no PAM_CAP=no RAISE_SETFCAP=no install",
    };
    let steps = vec![step::shell(context, &[], &[], script, &[]).await?];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

pub async fn build_expat(context: &mut ConfigContext) -> Result<String> {
    let name = "expat";
    let version = "2.7.3";
    let path = format!(
        "https://github.com/libexpat/libexpat/releases/download/R_2_7_3/{name}-{version}.tar.xz"
    );
    let source = ArtifactSource::new(name, &path).build();
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT\"
        pushd ./source/{name}/{name}-{version}
        ./configure --prefix=\"$VORPAL_OUTPUT\" --libdir=\"$VORPAL_OUTPUT/lib\" --disable-static --without-docbook --without-examples --without-tests
        make -j$(nproc)
        make install",
    };
    let steps = vec![step::shell(context, &[], &[], script, &[]).await?];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

pub async fn build_libffi(context: &mut ConfigContext) -> Result<String> {
    let name = "libffi";
    let version = "3.4.8";
    let path = format!(
        "https://github.com/libffi/libffi/releases/download/v{version}/{name}-{version}.tar.gz"
    );
    let source = ArtifactSource::new(name, &path).build();
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT\"
        pushd ./source/{name}/{name}-{version}
        ./configure --prefix=\"$VORPAL_OUTPUT\" --libdir=\"$VORPAL_OUTPUT/lib\" --disable-static --disable-docs
        make -j$(nproc)
        make install",
    };
    let steps = vec![step::shell(context, &[], &[], script, &[]).await?];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

pub async fn build_libdrm(
    context: &mut ConfigContext,
    cpython: &str,
    meson: &str,
    ninja: &str,
    pkg_config: &str,
) -> Result<String> {
    let name = "libdrm";
    let version = "2.4.125";
    let path = format!("https://dri.freedesktop.org/libdrm/{name}-{version}.tar.xz");
    let source = ArtifactSource::new(name, &path).build();
    let cpython_path = get_env_key(cpython);
    let meson_path = get_env_key(meson);
    let ninja_path = get_env_key(ninja);
    let pkg_config_path = get_env_key(pkg_config);
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT\"
        export PATH=\"{meson_path}/bin:{ninja_path}/bin:{pkg_config_path}/bin:{cpython_path}/bin:$PATH\"
        pushd ./source/{name}/{name}-{version}
        meson setup build --prefix=\"$VORPAL_OUTPUT\" --libdir=lib --buildtype=release \
            -Dudev=false -Dintel=disabled -Dradeon=disabled -Damdgpu=disabled -Dnouveau=disabled \
            -Dvmwgfx=disabled -Dfreedreno=disabled -Dvc4=disabled -Detnaviv=disabled \
            -Dvalgrind=disabled -Dcairo-tests=disabled -Dman-pages=disabled -Dtests=false
        ninja -C build
        meson install -C build --no-rebuild",
    };
    let steps = vec![
        step::shell(
            context,
            &[
                cpython.to_string(),
                meson.to_string(),
                ninja.to_string(),
                pkg_config.to_string(),
            ],
            &[],
            script,
            &[],
        )
        .await?,
    ];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

pub async fn build_wayland(
    context: &mut ConfigContext,
    cpython: &str,
    meson: &str,
    ninja: &str,
    pkg_config: &str,
    expat: &str,
    libffi: &str,
) -> Result<String> {
    let name = "wayland";
    let version = "1.24.0";
    let path = format!(
        "https://gitlab.freedesktop.org/wayland/wayland/-/releases/{version}/downloads/{name}-{version}.tar.xz"
    );
    let source = ArtifactSource::new(name, &path).build();
    let cpython_path = get_env_key(cpython);
    let meson_path = get_env_key(meson);
    let ninja_path = get_env_key(ninja);
    let pkg_config_path = get_env_key(pkg_config);
    let expat_path = get_env_key(expat);
    let libffi_path = get_env_key(libffi);
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT\"
        export PATH=\"{meson_path}/bin:{ninja_path}/bin:{pkg_config_path}/bin:{cpython_path}/bin:$PATH\"
        export PKG_CONFIG_PATH=\"{expat_path}/lib/pkgconfig:{libffi_path}/lib/pkgconfig\"
        export LD_LIBRARY_PATH=\"{expat_path}/lib:{libffi_path}/lib\"
        pushd ./source/{name}/{name}-{version}
        meson setup build --prefix=\"$VORPAL_OUTPUT\" --libdir=lib --buildtype=release \
            -Ddocumentation=false -Dtests=false -Ddtd_validation=false
        ninja -C build
        meson install -C build --no-rebuild",
    };
    let steps = vec![
        step::shell(
            context,
            &[
                cpython.to_string(),
                meson.to_string(),
                ninja.to_string(),
                pkg_config.to_string(),
                expat.to_string(),
                libffi.to_string(),
            ],
            &[],
            script,
            &[],
        )
        .await?,
    ];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

pub async fn build_wayland_protocols(
    context: &mut ConfigContext,
    cpython: &str,
    meson: &str,
    ninja: &str,
    pkg_config: &str,
    expat: &str,
    wayland: &str,
) -> Result<String> {
    let name = "wayland-protocols";
    let version = "1.45";
    let path = format!(
        "https://gitlab.freedesktop.org/wayland/wayland-protocols/-/releases/{version}/downloads/{name}-{version}.tar.xz"
    );
    let source = ArtifactSource::new(name, &path).build();
    let cpython_path = get_env_key(cpython);
    let meson_path = get_env_key(meson);
    let ninja_path = get_env_key(ninja);
    let pkg_config_path = get_env_key(pkg_config);
    let expat_path = get_env_key(expat);
    let wayland_path = get_env_key(wayland);
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT\"
        export PATH=\"{meson_path}/bin:{ninja_path}/bin:{pkg_config_path}/bin:{cpython_path}/bin:{wayland_path}/bin:$PATH\"
        export PKG_CONFIG_PATH=\"{wayland_path}/lib/pkgconfig\"
        export LD_LIBRARY_PATH=\"{expat_path}/lib:{wayland_path}/lib\"
        pushd ./source/{name}/{name}-{version}
        meson setup build --prefix=\"$VORPAL_OUTPUT\" --buildtype=release -Dtests=false
        ninja -C build
        meson install -C build --no-rebuild",
    };
    let steps = vec![
        step::shell(
            context,
            &[
                cpython.to_string(),
                meson.to_string(),
                ninja.to_string(),
                pkg_config.to_string(),
                expat.to_string(),
                wayland.to_string(),
            ],
            &[],
            script,
            &[],
        )
        .await?,
    ];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

pub async fn build_libxcrypt(context: &mut ConfigContext) -> Result<String> {
    let name = "libxcrypt";
    let version = "4.4.38";
    let path = format!(
        "https://github.com/besser82/{name}/releases/download/v{version}/{name}-{version}.tar.xz"
    );
    let source = ArtifactSource::new(name, &path).build();
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT\"
        pushd ./source/{name}/{name}-{version}
        ./configure \
            --prefix=\"$VORPAL_OUTPUT\" \
            --disable-static \
            --enable-hashes=strong,glibc \
            --enable-obsolete-api=no \
            --disable-failure-tokens
        make -j$(nproc)
        make install",
    };
    let steps = vec![step::shell(context, &[], &[], script, &[]).await?];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

/// Minimal `libudev` + `libsystemd` built from systemd 258.2 for build-time linking.
/// At runtime, binaries resolve `libudev.so.1` and `libsystemd.so.0` from the OS `/usr/lib`.
#[allow(clippy::too_many_arguments)]
pub async fn build_systemd_libs(
    context: &mut ConfigContext,
    cpython: &str,
    meson: &str,
    ninja: &str,
    pkg_config: &str,
    gperf: &str,
    jinja2: &str,
    libcap: &str,
) -> Result<String> {
    let libxcrypt = build_libxcrypt(context).await?;
    let name = "systemd-libs";
    let version = "258.2";
    let path = format!("https://github.com/systemd/systemd/archive/refs/tags/v{version}.tar.gz");
    let source = ArtifactSource::new(name, &path).build();
    let cpython_path = get_env_key(cpython);
    let meson_path = get_env_key(meson);
    let ninja_path = get_env_key(ninja);
    let pkg_config_path = get_env_key(pkg_config);
    let gperf_path = get_env_key(gperf);
    let jinja2_path = get_env_key(jinja2);
    let libcap_path = get_env_key(libcap);
    let libxcrypt_path = get_env_key(&libxcrypt);
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT\"
        export PATH=\"{meson_path}/bin:{ninja_path}/bin:{pkg_config_path}/bin:{gperf_path}/bin:{cpython_path}/bin:$PATH\"
        export PKG_CONFIG_PATH=\"{libcap_path}/lib/pkgconfig:{libxcrypt_path}/lib/pkgconfig:/usr/lib/pkgconfig\"
        export CPPFLAGS=\"-I{libcap_path}/include -I{libxcrypt_path}/include\"
        export CFLAGS=\"$CPPFLAGS\"
        export LDFLAGS=\"-L{libcap_path}/lib -L{libxcrypt_path}/lib\"
        export LIBRARY_PATH=\"{libcap_path}/lib:{libxcrypt_path}/lib\"
        export LD_LIBRARY_PATH=\"{libcap_path}/lib:{libxcrypt_path}/lib\"
        export PYTHONPATH=\"{jinja2_path}/lib/python/site-packages\"
        pushd ./source/{name}/systemd-{version}
        meson setup build \
            --prefix=\"$VORPAL_OUTPUT\" \
            --libdir=lib \
            --buildtype=release \
            -Dmode=release \
            -Dauto_features=disabled \
            -Dlibmount=enabled \
            -Dblkid=enabled \
            -Dnetworkd=false \
            -Dresolve=false \
            -Dtimesyncd=false \
            -Dhwdb=false \
            -Dsysusers=false \
            -Dtmpfiles=false \
            -Dlogind=false \
            -Dhostnamed=false \
            -Dlocaled=false \
            -Dtimedated=false \
            -Dmachined=false \
            -Dportabled=false \
            -Dsysext=false \
            -Duserdb=false \
            -Dfirstboot=false \
            -Dkernel-install=false \
            -Dvconsole=false \
            -Dman=disabled \
            -Dhtml=disabled \
            -Dtranslations=false \
            -Dtests=false \
            -Dinstall-tests=false
        TARGETS=$(ninja -C build -t targets all | cut -d: -f1 | grep -E '^(libudev[.]so[.0-9]+|libsystemd[.]so[.0-9]+|src/lib(udev|systemd)/lib(udev|systemd)[.]pc)$')
        ninja -C build $TARGETS
        mkdir -p \"$VORPAL_OUTPUT/lib/pkgconfig\" \"$VORPAL_OUTPUT/include/systemd\"
        for f in build/libudev.so* build/libsystemd.so*; do
            [ -d \"$f\" ] && continue
            cp -a \"$f\" \"$VORPAL_OUTPUT/lib/\"
        done
        cp -a \"{libcap_path}\"/lib/libcap.so* \"$VORPAL_OUTPUT/lib/\"
        UDEV_SO=$(basename $(ls \"$VORPAL_OUTPUT\"/lib/libudev.so.1.* | head -n 1))
        SD_SO=$(basename $(ls \"$VORPAL_OUTPUT\"/lib/libsystemd.so.0.* | head -n 1))
        ln -sf \"$UDEV_SO\" \"$VORPAL_OUTPUT/lib/libudev.so.1\"
        ln -sf libudev.so.1 \"$VORPAL_OUTPUT/lib/libudev.so\"
        ln -sf \"$SD_SO\" \"$VORPAL_OUTPUT/lib/libsystemd.so.0\"
        ln -sf libsystemd.so.0 \"$VORPAL_OUTPUT/lib/libsystemd.so\"
        cp -a src/libudev/libudev.h \"$VORPAL_OUTPUT/include/\"
        cp -a src/systemd/sd-*.h src/systemd/_sd-common.h \"$VORPAL_OUTPUT/include/systemd/\"
        cp -a build/src/libudev/libudev.pc build/src/libsystemd/libsystemd.pc \"$VORPAL_OUTPUT/lib/pkgconfig/\"
        sed -i '/^Requires\\.private:/d' \"$VORPAL_OUTPUT/lib/pkgconfig/\"*.pc
        test -f \"$VORPAL_OUTPUT/lib/pkgconfig/libudev.pc\"
        test -f \"$VORPAL_OUTPUT/lib/pkgconfig/libsystemd.pc\"",
    };
    let steps = vec![
        step::shell(
            context,
            &[
                cpython.to_string(),
                meson.to_string(),
                ninja.to_string(),
                pkg_config.to_string(),
                gperf.to_string(),
                jinja2.to_string(),
                libcap.to_string(),
                libxcrypt,
            ],
            &[],
            script,
            &[],
        )
        .await?,
    ];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

/// Minimal link-only Mesa (`libgbm` + `libEGL` + `libGLESv2` headers and SONAME libs, zero LLVM).
/// User binaries do NOT add this to RPATH; at runtime they resolve from `/run/opengl-driver/lib`.
#[allow(clippy::too_many_arguments)]
pub async fn build_mesa_stubs(
    context: &mut ConfigContext,
    cpython: &str,
    meson: &str,
    ninja: &str,
    pkg_config: &str,
    flex: &str,
    mako: &str,
    expat: &str,
    libffi: &str,
    libdrm: &str,
    wayland: &str,
    wayland_protocols: &str,
) -> Result<String> {
    let name = "mesa-stubs";
    let version = "25.0.7";
    let path = format!("https://archive.mesa3d.org/mesa-{version}.tar.xz");
    let source = ArtifactSource::new(name, &path).build();
    let cpython_path = get_env_key(cpython);
    let meson_path = get_env_key(meson);
    let ninja_path = get_env_key(ninja);
    let pkg_config_path = get_env_key(pkg_config);
    let flex_path = get_env_key(flex);
    let mako_path = get_env_key(mako);
    let expat_path = get_env_key(expat);
    let libffi_path = get_env_key(libffi);
    let libdrm_path = get_env_key(libdrm);
    let wayland_path = get_env_key(wayland);
    let wayland_protocols_path = get_env_key(wayland_protocols);
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT\"
        export PATH=\"{meson_path}/bin:{ninja_path}/bin:{pkg_config_path}/bin:{flex_path}/bin:{cpython_path}/bin:{wayland_path}/bin:$PATH\"
        export PKG_CONFIG_PATH=\"{expat_path}/lib/pkgconfig:{libffi_path}/lib/pkgconfig:{libdrm_path}/lib/pkgconfig:{wayland_path}/lib/pkgconfig:{wayland_protocols_path}/share/pkgconfig:/usr/lib/pkgconfig\"
        export PYTHONPATH=\"{mako_path}/lib/python/site-packages\"
        export CPPFLAGS=\"-I{expat_path}/include -I{libffi_path}/include -I{libdrm_path}/include -I{wayland_path}/include\"
        export CFLAGS=\"$CPPFLAGS\"
        export CXXFLAGS=\"$CPPFLAGS\"
        export LDFLAGS=\"-L{expat_path}/lib -L{libffi_path}/lib -L{libdrm_path}/lib -L{wayland_path}/lib\"
        export LIBRARY_PATH=\"{expat_path}/lib:{libffi_path}/lib:{libdrm_path}/lib:{wayland_path}/lib\"
        export LD_LIBRARY_PATH=\"{expat_path}/lib:{libffi_path}/lib:{libdrm_path}/lib:{wayland_path}/lib\"
        pushd ./source/{name}/mesa-{version}
        meson setup build \
            --prefix=\"$VORPAL_OUTPUT\" \
            --libdir=lib \
            --buildtype=release \
            -Dplatforms=wayland \
            -Dgallium-drivers=softpipe \
            -Dvulkan-drivers= \
            -Dglx=disabled \
            -Degl=enabled \
            -Dgles1=disabled \
            -Dgles2=enabled \
            -Dgbm=enabled \
            -Dllvm=disabled \
            -Dglvnd=disabled \
            -Dzstd=disabled \
            -Dlibunwind=disabled \
            -Dlmsensors=disabled \
            -Dvalgrind=disabled \
            -Dvideo-codecs= \
            -Dshader-cache=disabled \
            -Dxmlconfig=disabled
        ninja -C build
        meson install -C build --no-rebuild
        test -f \"$VORPAL_OUTPUT/lib/pkgconfig/gbm.pc\"
        test -f \"$VORPAL_OUTPUT/lib/pkgconfig/egl.pc\"",
    };
    let steps = vec![
        step::shell(
            context,
            &[
                cpython.to_string(),
                meson.to_string(),
                ninja.to_string(),
                pkg_config.to_string(),
                flex.to_string(),
                mako.to_string(),
                expat.to_string(),
                libffi.to_string(),
                libdrm.to_string(),
                wayland.to_string(),
                wayland_protocols.to_string(),
            ],
            &[],
            script,
            &[],
        )
        .await?,
    ];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

pub async fn build_pkg_config(context: &mut ConfigContext) -> Result<String> {
    let name = "pkg-config";
    let version = "0.29.2";
    let path = format!("https://pkgconfig.freedesktop.org/releases/{name}-{version}.tar.gz");
    let source = ArtifactSource::new(name, &path).build();
    let script = formatdoc! {"
        mkdir -p \"$VORPAL_OUTPUT\"
        pushd ./source/{name}/{name}-{version}
        ./configure \
            --prefix=\"$VORPAL_OUTPUT\" \
            --with-internal-glib \
            --disable-host-tool \
            CFLAGS=\"-std=gnu17\"
        make -j$(nproc)
        make install
        test -x \"$VORPAL_OUTPUT/bin/pkg-config\"",
    };
    let steps = vec![step::shell(context, &[], &[], script, &[]).await?];
    Artifact::new(name, steps, vec![Aarch64Linux, X8664Linux])
        .with_sources(vec![source])
        .build(context)
        .await
}

pub struct BaseBuildTools {
    pub cpython: String,
    pub meson: String,
    pub ninja: String,
    pub pkg_config: String,
}

impl BaseBuildTools {
    pub async fn build(context: &mut ConfigContext) -> Result<Self> {
        let cpython = build_cpython(context).await?;
        let meson = build_meson(context, &cpython).await?;
        let ninja = build_ninja(context).await?;
        let pkg_config = build_pkg_config(context).await?;
        Ok(Self {
            cpython,
            meson,
            ninja,
            pkg_config,
        })
    }
}
