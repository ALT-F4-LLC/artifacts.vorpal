use anyhow::Result;
use vorpal_artifacts::{
    artifact::{
        abtop::Abtop, agento11y::Agento11y, alacritty::Alacritty, argocd::Argocd, awscli2::Awscli2,
        azure_cli::AzureCli, bash_language_server::BashLanguageServer, bat::Bat, beads::Beads,
        bottom::Bottom, btop::Btop, cairo::Cairo, cmake::Cmake, crane::Crane, cue::Cue,
        dejavu_fonts::DejavuFonts, delta::Delta, direnv::Direnv, discord::Discord,
        dockerfile_language_server::DockerfileLanguageServer, doppler::Doppler, eksctl::Eksctl,
        fd::Fd, ffmpeg::Ffmpeg, firefox::Firefox, fluxcd::Fluxcd, fontconfig::Fontconfig,
        freetype::Freetype, fribidi::Fribidi, fzf::Fzf, gitleaks::Gitleaks, glib::Glib, glow::Glow,
        golangci_lint::GolangciLint, govulncheck::Govulncheck, gpg::Gpg, gum::Gum,
        harfbuzz::Harfbuzz, helm::Helm, herdr::Herdr, htop::Htop, hunk::Hunk, jj::Jj, jq::Jq,
        json_c::JsonC, just::Just, k9s::K9s, kind::Kind, kn::Kn, kubectl::Kubectl,
        kubeseal::Kubeseal, lazygit::Lazygit, less::Less, libassuan::Libassuan,
        libdisplay_info::LibdisplayInfo, libevdev::Libevdev, libevent::Libevent,
        libgcrypt::Libgcrypt, libgpg_error::LibgpgError, libinput::Libinput, libksba::Libksba,
        libpng::Libpng, libuv::Libuv, libwebsockets::Libwebsockets, libxkbcommon::Libxkbcommon,
        lima::Lima, lua_language_server::LuaLanguageServer, mbedtls::Mbedtls, mtdev::Mtdev,
        ncurses::Ncurses, neovim::Neovim, nginx::Nginx, niri::Niri, nnn::Nnn, npth::Npth, op::Op,
        openapi_generator_cli::OpenapiGeneratorCli, opencode::Opencode, openjdk::Openjdk,
        pango::Pango, pcre2::Pcre2, pi::Pi, pixman::Pixman, pkg_config::PkgConfig,
        readline::Readline, ripgrep::Ripgrep, rumdl::Rumdl, sccache::Sccache, seatd::Seatd,
        sesh::Sesh, skopeo::Skopeo, sqlite3::Sqlite3, starship::Starship, talosctl::Talosctl,
        terraform::Terraform, terraform_docs::TerraformDocs, terraform_ls::TerraformLs, tmux::Tmux,
        tree_sitter::TreeSitter, ttyd::Ttyd, typescript::Typescript,
        typescript_language_server::TypescriptLanguageServer, umoci::Umoci, uv::Uv, vhs::Vhs,
        virtctl::Virtctl, vscode::Vscode, vscode_langservers_extracted::VscodeLangserversExtracted,
        x264::X264, xkeyboard_config::XkeyboardConfig, yaml_language_server::YamlLanguageServer,
        yq::Yq, zoxide::Zoxide, zsh::Zsh,
    },
    ProjectEnvironment, DEFAULT_SYSTEMS,
};
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    context::get_context,
};

#[tokio::main]
async fn main() -> Result<()> {
    let mut owned_context = get_context().await?;
    let context = &mut owned_context;

    // Artifacts

    Abtop::new().build(context).await?;
    Agento11y::new().build(context).await?;
    Argocd::new().build(context).await?;
    Awscli2::new().build(context).await?;
    AzureCli::new().build(context).await?;
    BashLanguageServer::new().build(context).await?;
    Bat::new().build(context).await?;
    Beads::new().build(context).await?;
    Bottom::new().build(context).await?;
    Cmake::new().build(context).await?;
    Crane::new().build(context).await?;
    Cue::new().build(context).await?;
    Delta::new().build(context).await?;
    Direnv::new().build(context).await?;
    DockerfileLanguageServer::new().build(context).await?;
    Doppler::new().build(context).await?;
    Eksctl::new().build(context).await?;
    Fd::new().build(context).await?;
    Ffmpeg::new().build(context).await?;
    Firefox::new().build(context).await?;
    Fluxcd::new().build(context).await?;
    Fzf::new().build(context).await?;
    Gitleaks::new().build(context).await?;
    Glow::new().build(context).await?;
    GolangciLint::new().build(context).await?;
    Govulncheck::new().build(context).await?;
    Gpg::new().build(context).await?;
    Gum::new().build(context).await?;
    Helm::new().build(context).await?;
    Herdr::new().build(context).await?;
    Htop::new().build(context).await?;
    Hunk::new().build(context).await?;
    Jj::new().build(context).await?;
    Jq::new().build(context).await?;
    JsonC::new().build(context).await?;
    Just::new().build(context).await?;
    K9s::new().build(context).await?;
    Kind::new().build(context).await?;
    Kn::new().build(context).await?;
    Kubectl::new().build(context).await?;
    Kubeseal::new().build(context).await?;
    Lazygit::new().build(context).await?;
    Less::new().build(context).await?;
    Libassuan::new().build(context).await?;
    Libevent::new().build(context).await?;
    Libgcrypt::new().build(context).await?;
    LibgpgError::new().build(context).await?;
    Libksba::new().build(context).await?;
    Libuv::new().build(context).await?;
    Libwebsockets::new().build(context).await?;
    Lima::new().build(context).await?;
    LuaLanguageServer::new().build(context).await?;
    Mbedtls::new().build(context).await?;
    Ncurses::new().build(context).await?;
    Neovim::new().build(context).await?;
    Nginx::new().build(context).await?;
    Nnn::new().build(context).await?;
    Npth::new().build(context).await?;
    Op::new().build(context).await?;
    OpenapiGeneratorCli::new().build(context).await?;
    Opencode::new().build(context).await?;
    Openjdk::new().build(context).await?;
    Pi::new().build(context).await?;
    PkgConfig::new().build(context).await?;
    Readline::new().build(context).await?;
    Ripgrep::new().build(context).await?;
    Rumdl::new().build(context).await?;
    Sccache::new().build(context).await?;
    Sesh::new().build(context).await?;
    Skopeo::new().build(context).await?;
    Sqlite3::new().build(context).await?;
    Starship::new().build(context).await?;
    Talosctl::new().build(context).await?;
    Terraform::new().build(context).await?;
    TerraformDocs::new().build(context).await?;
    TerraformLs::new().build(context).await?;
    Tmux::new().build(context).await?;
    TreeSitter::new().build(context).await?;
    Ttyd::new().build(context).await?;
    Typescript::new().build(context).await?;
    TypescriptLanguageServer::new().build(context).await?;
    Umoci::new().build(context).await?;
    Uv::new().build(context).await?;
    Vhs::new().build(context).await?;
    Virtctl::new().build(context).await?;
    Vscode::new().build(context).await?;
    VscodeLangserversExtracted::new().build(context).await?;
    X264::new().build(context).await?;
    YamlLanguageServer::new().build(context).await?;
    Yq::new().build(context).await?;
    Zoxide::new().build(context).await?;
    Zsh::new().build(context).await?;

    if matches!(context.get_system(), Aarch64Linux | X8664Linux) {
        Alacritty::new().build(context).await?;
        Btop::new().build(context).await?;
        Cairo::new().build(context).await?;
        DejavuFonts::new().build(context).await?;

        if matches!(context.get_system(), X8664Linux) {
            Discord::new().build(context).await?;
        }

        Fontconfig::new().build(context).await?;
        Freetype::new().build(context).await?;
        Fribidi::new().build(context).await?;
        Glib::new().build(context).await?;
        Harfbuzz::new().build(context).await?;
        LibdisplayInfo::new().build(context).await?;
        Libevdev::new().build(context).await?;
        Libinput::new().build(context).await?;
        Libpng::new().build(context).await?;
        Libxkbcommon::new().build(context).await?;
        Mtdev::new().build(context).await?;
        Niri::new().build(context).await?;
        Pango::new().build(context).await?;
        Pcre2::new().build(context).await?;
        Pixman::new().build(context).await?;
        Seatd::new().build(context).await?;
        XkeyboardConfig::new().build(context).await?;
    }

    // Development Environment

    ProjectEnvironment::new("dev", DEFAULT_SYSTEMS.to_vec())
        .build(context)
        .await?;

    owned_context.run().await
}
