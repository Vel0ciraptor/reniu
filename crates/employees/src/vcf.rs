// Generación de tarjetas de contacto vCard (formato .vcf)
// Compatible con iPhone y Android. UTF-8, MIME: text/vcard

use crate::EmployeePublicProfile;

/// Generar contenido vCard v3.0 desde el perfil público
pub fn generate_vcf(profile: &EmployeePublicProfile, base_url: &str) -> String {
    let mut vcf = String::with_capacity(512);

    vcf.push_str("BEGIN:VCARD\r\n");
    vcf.push_str("VERSION:3.0\r\n");

    let name_parts: Vec<&str> = profile.full_name.splitn(2, ' ').collect();
    let (first, last) = match name_parts.as_slice() {
        [first] => (*first, ""),
        [first, last] => (*first, *last),
        _ => (profile.full_name.as_str(), ""),
    };
    vcf.push_str(&format!("N:{};{};;;\r\n", last, first));
    vcf.push_str(&format!("FN:{}\r\n", profile.full_name));

    vcf.push_str("ORG:RENIU\r\n");
    vcf.push_str(&format!("TITLE:{}\r\n", profile.job_title));

    if let Some(ref phone) = profile.phone {
        vcf.push_str(&format!("TEL;TYPE=CELL:{}\r\n", phone));
    }
    if let Some(ref whatsapp) = profile.whatsapp {
        if profile.phone.as_deref() != Some(whatsapp.as_str()) {
            vcf.push_str(&format!("TEL;TYPE=CELL,WORK:{}\r\n", whatsapp));
        }
    }
    if let Some(ref email) = profile.email {
        vcf.push_str(&format!("EMAIL;TYPE=WORK:{}\r\n", email));
    }
    if let Some(ref linkedin) = profile.linkedin_url {
        vcf.push_str(&format!("URL;TYPE=LinkedIn:{}\r\n", linkedin));
    }

    let profile_url = format!("{}/equipo/{}", base_url.trim_end_matches('/'), profile.slug);
    vcf.push_str(&format!("URL:{}\r\n", profile_url));

    if let Some(ref location) = profile.location {
        vcf.push_str(&format!("ADR;TYPE=WORK:;;;{};;;Bolivia\r\n", location));
    }

    if !profile.specialties.is_empty() {
        let specs = profile.specialties.join(", ");
        vcf.push_str(&format!("NOTE:Especialidades: {}\r\n", specs));
    }

    vcf.push_str("END:VCARD\r\n");
    vcf
}

/// Nombre de archivo sugerido para la descarga
pub fn vcf_filename(profile: &EmployeePublicProfile) -> String {
    let name = profile.full_name.replace(' ', "_");
    format!("{}.vcf", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_vcard_excluding_private_fields() {
        let profile = EmployeePublicProfile {
            full_name: "Oscar Zabala".into(),
            job_title: "Gerente General".into(),
            department: Some("Gerencia General".into()),
            bio: None,
            photo_url: None,
            phone: Some("+59176382164".into()),
            whatsapp: None, // oculto por privacidad
            email: Some("ozabala@reniusrl.com".into()),
            linkedin_url: None,
            website_url: None,
            location: Some("Santa Cruz".into()),
            slug: "oscar-zabala".into(),
            specialties: vec!["Fotovoltaica".into()],
        };

        let vcf = generate_vcf(&profile, "https://www.reniusrl.com");
        assert!(vcf.contains("BEGIN:VCARD\r\n"));
        assert!(vcf.contains("FN:Oscar Zabala\r\n"));
        assert!(vcf.contains("ORG:RENIU\r\n"));
        assert!(vcf.contains("TEL;TYPE=CELL:+59176382164\r\n"));
        assert!(vcf.contains("EMAIL;TYPE=WORK:ozabala@reniusrl.com\r\n"));
        assert!(vcf.contains("URL:https://www.reniusrl.com/equipo/oscar-zabala\r\n"));
        assert!(!vcf.contains("TEL;TYPE=CELL,WORK:"));
        assert_eq!(vcf_filename(&profile), "Oscar_Zabala.vcf");
    }
}
