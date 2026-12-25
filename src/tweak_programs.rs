//! Neverours Tweaker - Discovered Tweak Programs
//! 
//! Research-based list of effective and stable tweak programs found on the web.
//! These are programs that optimize Windows without compromising system stability.

/// Discovered stable tweak programs from web analysis
pub struct DiscoveredTweakPrograms;

impl DiscoveredTweakPrograms {
    /// Network optimization tools
    pub const NETWORK_OPTIMIZER: &'static str = "Wintory";
    
    /// System optimization suites
    pub const SYSTEM_OPTIMIZER: &'static str = "Ultimate Windows Tweaker 5";
    
    /// Privacy-focused tweaking
    pub const PRIVACY_TOOL: &'static str = "W10Privacy / W10Privacy++";
    
    /// Open-source optimizer
    pub const OPEN_SOURCE_OPTIMIZER: &'static str = "Retune X";
    
    /// Gaming performance optimizer
    pub const GAMING_OPTIMIZER: &'static str = "Atlas OS";
    
    /// General utility and debloating
    pub const DEBLOATING_TOOL: &'static str = "Winhance";
    
    /// Privacy control center
    pub const PRIVACY_CONTROLLER: &'static str = "O&O ShutUp10++";
    
    /// Context menu and explorer tweaker
    pub const CONTEXT_MENU_TOOL: &'static str = "Winaero Tweaker";
    
    /// Microsoft's official tool
    pub const MICROSOFT_TOOL: &'static str = "Microsoft PC Manager";
    
    /// Comprehensive tweaking tool
    pub const COMPREHENSIVE_TOOL: &'static str = "TweakPower";
    
    /// Digital Markets Act support
    pub const DMA_TOOL: &'static str = "Wintoys";
    
    /// List of all discovered stable tweak programs
    pub fn all() -> &'static [&'static str] {
        &[
            Self::NETWORK_OPTIMIZER,
            Self::SYSTEM_OPTIMIZER,
            Self::PRIVACY_TOOL,
            Self::OPEN_SOURCE_OPTIMIZER,
            Self::GAMING_OPTIMIZER,
            Self::DEBLOATING_TOOL,
            Self::PRIVACY_CONTROLLER,
            Self::CONTEXT_MENU_TOOL,
            Self::MICROSOFT_TOOL,
            Self::COMPREHENSIVE_TOOL,
            Self::DMA_TOOL,
        ]
    }
    
    /// Get descriptions for each tweak program
    pub fn descriptions() -> &'static [&'static str] {
        &[
            "Modern, open-source Windows optimizer with 50+ tweaks for privacy, performance, and customization",
            "Popular freeware with over 200 tweaks for Windows 10/11 including system info, customization, performance, and security sections",
            "Free tool to disable Windows telemetry, tracking, and privacy-invasive features with one click",
            "Advanced open-source optimizer with deeper control than Wintory, includes service optimization and privacy enhancements",
            "Atlas OS - modifies Windows 11 for maximum performance, privacy, and reduced background activity (up to 3hrs more battery life)",
            "Open-source Swiss Army knife for Windows: debloating, optimization, privacy, and update control",
            "Disables Windows telemetry and data collection; can be used as portable version during installation",
            "Change Windows context menus, explorer design, taskbar, and ribbon; supports Windows 7-11",
            "Microsoft's official PC cleanup and optimization tool with health check and deep cleanup features",
            "Tweaking tool with cleaning, optimizing, and configuration features for Windows performance",
            "Modern Windows optimizer with DMA support, privacy tweaks, and DMA unlock for EU users",
        ]
    }
    
    /// Get system requirements for each program
    pub fn requirements() -> &'static [&'static str] {
        &[
            "Windows 10/11, .NET Framework 4.8+",
            "Windows 10/11, ~2MB disk space",
            "Windows 10/11, admin rights recommended",
            "Windows 10/11, .NET Framework 4.7+",
            "Windows 11 Pro/Education/Enterprise (64-bit)",
            "Windows 10/11, .NET Framework 4.8+",
            "Windows 10/11, admin rights recommended",
            "Windows 7/8/10/11, ~5MB disk space",
            "Windows 10/11, admin rights recommended",
            "Windows 10/11, ~3MB disk space",
            "Windows 10/11, .NET Framework 4.8+",
        ]
    }
    
    /// Get safety ratings for each program (1-10, 10 being safest)
    pub fn safety_ratings() -> &'static [i32] {
        &[9, 8, 10, 8, 7, 8, 9, 8, 9, 7, 8]
    }
    
    /// Get primary focus of each program
    pub fn primary_focus() -> &'static [&'static str] {
        &[
            "Privacy & Performance",
            "Comprehensive Tweaks",
            "Privacy",
            "Advanced Optimization",
            "Performance & Privacy",
            "Debloating & Optimization",
            "Privacy Control",
            "Customization",
            "System Health",
            "Performance Optimization",
            "Privacy & DMA",
        ]
    }
}