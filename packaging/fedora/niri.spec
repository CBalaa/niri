# Package an already tested release binary using the original custom RPM layout.
%global debug_package %{nil}
%global __strip /bin/true
%{!?build_release:%global build_release 3.mouse.navigation.shm.overviewzoom}

Name:           niri
Version:        26.04
Release:        %{build_release}%{?dist}
Summary:        Scrollable-tiling Wayland compositor
License:        GPL-3.0-or-later
URL:            https://github.com/niri-wm/niri

Requires:       mesa-dri-drivers
Requires:       mesa-libEGL
Requires:       libwayland-server
Requires:       xwayland-satellite >= 0.7

%description
A scrollable-tiling Wayland compositor.
This custom build preserves configurable mouse navigation and PipeWire SHM
screen sharing, and adds animated overview zoom controls.

%install
install -Dm755 "%{source_root}/target/release/niri" "%{buildroot}%{_bindir}/niri"
install -Dm755 "%{source_root}/resources/niri-session" "%{buildroot}%{_bindir}/niri-session"
install -Dm644 "%{source_root}/resources/niri.desktop" "%{buildroot}%{_datadir}/wayland-sessions/niri.desktop"
install -Dm644 "%{source_root}/resources/niri-portals.conf" "%{buildroot}%{_datadir}/xdg-desktop-portal/niri-portals.conf"
install -Dm644 "%{source_root}/resources/niri.service" "%{buildroot}%{_userunitdir}/niri.service"
install -Dm644 "%{source_root}/resources/niri-shutdown.target" "%{buildroot}%{_userunitdir}/niri-shutdown.target"
install -Dm644 "%{completions_root}/niri" "%{buildroot}%{bash_completions_dir}/niri"
install -Dm644 "%{completions_root}/niri.fish" "%{buildroot}%{fish_completions_dir}/niri.fish"
install -Dm644 "%{completions_root}/_niri" "%{buildroot}%{zsh_completions_dir}/_niri"
install -Dm644 "%{source_root}/LICENSE" "%{buildroot}%{_docdir}/niri/LICENSE"
install -Dm644 "%{source_root}/README.md" "%{buildroot}%{_docdir}/niri/README.md"
install -Dm644 "%{source_root}/resources/default-config.kdl" "%{buildroot}%{_docdir}/niri/default-config.kdl"
mkdir -p "%{buildroot}%{_docdir}/niri/wiki"
cp -a "%{source_root}/docs/wiki/." "%{buildroot}%{_docdir}/niri/wiki/"

%files
%defattr(-,root,root,-)
%license %{_docdir}/niri/LICENSE
%doc %{_docdir}/niri/README.md
%doc %{_docdir}/niri/default-config.kdl
%doc %{_docdir}/niri/wiki
%{_bindir}/niri
%{_bindir}/niri-session
%{_datadir}/wayland-sessions/niri.desktop
%dir %{_datadir}/xdg-desktop-portal
%{_datadir}/xdg-desktop-portal/niri-portals.conf
%{_userunitdir}/niri.service
%{_userunitdir}/niri-shutdown.target
%{bash_completions_dir}/niri
%{fish_completions_dir}/niri.fish
%{zsh_completions_dir}/_niri
