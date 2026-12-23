# Binary-only release spec: CI builds the executable and packaging/stage.sh makes
# the tree that %install copies, so the file list mirrors stage.sh.
# Pass the version and stage dir from packaging/build-rpm.sh.
%global debug_package %{nil}
# No %changelog: the version is passed in at build time, so a static entry would go stale.
%global source_date_epoch_from_changelog 0

Name:           chilen
Version:        %{chilen_version}
Release:        1%{?dist}
Summary:        Fully offline, blazingly fast music player for your library
License:        GPL-3.0-or-later
URL:            https://chilen.dev
# Ubuntu's rpmbuild has no soname-to-package dependency generator.
AutoReqProv:    no
Requires:       alsa-lib
Requires:       libxkbcommon

%description
Chilen plays the music files you already own. It indexes your library locally and works
fully offline.

%install
mkdir -p %{buildroot}
cp -a %{chilen_stage}/. %{buildroot}/

%files
%{_bindir}/chilen
%{_datadir}/applications/dev.tpaau.Chilen.desktop
%{_datadir}/icons/hicolor/scalable/apps/dev.tpaau.Chilen.svg
%{_datadir}/metainfo/dev.tpaau.Chilen.metainfo.xml
%dir %{_datadir}/doc/chilen
%{_datadir}/doc/chilen/LICENSE
%{_datadir}/doc/chilen/README.md
