fn main() {
    // Recompila el recurso del .exe (icono) cuando cambian los iconos.
    println!("cargo:rerun-if-changed=icons");
    // En release la app pide permisos de administrador (necesarios para HKLM, servicios y powercfg).
    // En debug se ejecuta sin elevar para poder probar la interfaz sin tocar el sistema.
    let release = std::env::var("PROFILE").map(|p| p == "release").unwrap_or(false);
    let mut windows = tauri_build::WindowsAttributes::new();
    if release {
        windows = windows.app_manifest(
            r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
        processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*" />
    </dependentAssembly>
  </dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="requireAdministrator" uiAccess="false" />
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>"#,
        );
    }
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows))
        .expect("failed to run tauri build script");
}
