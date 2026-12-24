fn main() -> anyhow::Result<()> {
    #[cfg(not(target_os = "android"))]
    {
        sysarch_desktop::run_desktop()
    }
    #[cfg(target_os = "android")]
    {
        Ok(())
    }
}
