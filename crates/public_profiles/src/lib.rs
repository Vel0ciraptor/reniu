// RENIU Solar Platform — Public Profiles crate
// Helpers de presentación pública de trabajadores

use reniu_employees::{vcf, EmployeePublicProfile};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareCardMetadata {
    pub public_url: String,
    pub vcf_url: String,
    pub qr_png_url: String,
    pub qr_svg_url: String,
    pub vcf_filename: String,
}

pub fn build_share_metadata(profile: &EmployeePublicProfile, base_url: &str) -> ShareCardMetadata {
    let base = base_url.trim_end_matches('/');
    ShareCardMetadata {
        public_url: format!("{base}/equipo/{}", profile.slug),
        vcf_url: format!("{base}/api/public/employees/{}/contact.vcf", profile.slug),
        qr_png_url: format!("{base}/api/public/employees/{}/qr.png", profile.slug),
        qr_svg_url: format!("{base}/api/public/employees/{}/qr.svg", profile.slug),
        vcf_filename: vcf::vcf_filename(profile),
    }
}
