Name:           dbsutra
Version:        0.1.0
Release:        1%{?dist}
Summary:        Native GPU-accelerated multi-database IDE built with Rust and GPUI

License:        Apache-2.0
URL:            https://dbsutra.cc.cd
Source0:        %{name}-%{version}.tar.gz

BuildRequires:  cargo rust cmake clang pkgconfig
BuildRequires:  fontconfig-devel freetype-devel libX11-devel libxcb-devel libxkbcommon-devel libxkbcommon-x11-devel vulkan-loader-devel wayland-devel
Requires:       fontconfig freetype libX11 libxcb libxkbcommon libxkbcommon-x11 vulkan-loader wayland

%description
DBSutra is a high-performance native multi-database client built with Rust and GPUI,
supporting PostgreSQL, MySQL, MariaDB, SQLite, libSQL, DuckDB, MongoDB, Redis, Valkey,
ClickHouse, and SQL Server, with Lua customization and external driver plugins.

%prep
%autosetup

%build
cargo build --release --locked -p dbsutra-app

%install
install -Dm755 target/release/dbsutra %{buildroot}%{_bindir}/dbsutra
install -Dm644 packaging/linux/dev.dbsutra.DBSutra.desktop %{buildroot}%{_datadir}/applications/dev.dbsutra.DBSutra.desktop
install -Dm644 packaging/linux/dev.dbsutra.DBSutra.metainfo.xml %{buildroot}%{_datadir}/metainfo/dev.dbsutra.DBSutra.metainfo.xml
install -Dm644 packaging/assets/dbsutra.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/dev.dbsutra.DBSutra.svg

%files
%{_bindir}/dbsutra
%{_datadir}/applications/dev.dbsutra.DBSutra.desktop
%{_datadir}/metainfo/dev.dbsutra.DBSutra.metainfo.xml
%{_datadir}/icons/hicolor/scalable/apps/dev.dbsutra.DBSutra.svg
