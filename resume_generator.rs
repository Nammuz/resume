use std::fs::File;
use std::io::Write;

fn main() -> std::io::Result<()> {
    let pdf_content = generate_pdf();
    let mut file = File::create("resume.pdf")?;
    file.write_all(pdf_content.as_bytes())?;
    println!("PDF generated successfully: resume.pdf");
    Ok(())
}

fn generate_pdf() -> String {
    // PDF objects will be collected here
    let mut objects = Vec::new();
    let mut object_offsets = Vec::new();
    
    // Object 1: Catalog
    objects.push("1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n".to_string());
    
    // Object 2: Pages
    objects.push("2 0 obj\n<< /Type /Pages /Kids [3 0 R 4 0 R 5 0 R 6 0 R] /Count 4 >>\nendobj\n".to_string());
    
    // Object 3: Page 1
    objects.push("3 0 obj\n<< /Type /Page /Parent 2 0 R /Resources 7 0 R /MediaBox [0 0 612 792] /Contents 8 0 R >>\nendobj\n".to_string());
    
    // Object 4: Page 2
    objects.push("4 0 obj\n<< /Type /Page /Parent 2 0 R /Resources 7 0 R /MediaBox [0 0 612 792] /Contents 9 0 R >>\nendobj\n".to_string());
    
    // Object 5: Page 3
    objects.push("5 0 obj\n<< /Type /Page /Parent 2 0 R /Resources 7 0 R /MediaBox [0 0 612 792] /Contents 10 0 R >>\nendobj\n".to_string());
    
    // Object 6: Page 4
    objects.push("6 0 obj\n<< /Type /Page /Parent 2 0 R /Resources 7 0 R /MediaBox [0 0 612 792] /Contents 11 0 R >>\nendobj\n".to_string());
    
    // Object 7: Resources (Font)
    objects.push("7 0 obj\n<< /Font << /F1 << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> /F2 << /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >> >> >>\nendobj\n".to_string());
    
    // Object 8: Content Stream for Page 1
    let page1_content = create_page1_content();
    let page1_stream = format!("8 0 obj\n<< /Length {} >>\nstream\n{}\nendstream\nendobj\n", page1_content.len(), page1_content);
    objects.push(page1_stream);
    
    // Object 9: Content Stream for Page 2
    let page2_content = create_page2_content();
    let page2_stream = format!("9 0 obj\n<< /Length {} >>\nstream\n{}\nendstream\nendobj\n", page2_content.len(), page2_content);
    objects.push(page2_stream);
    
    // Object 10: Content Stream for Page 3
    let page3_content = create_page3_content();
    let page3_stream = format!("10 0 obj\n<< /Length {} >>\nstream\n{}\nendstream\nendobj\n", page3_content.len(), page3_content);
    objects.push(page3_stream);
    
    // Object 11: Content Stream for Page 4
    let page4_content = create_page4_content();
    let page4_stream = format!("11 0 obj\n<< /Length {} >>\nstream\n{}\nendstream\nendobj\n", page4_content.len(), page4_content);
    objects.push(page4_stream);
    
    // Build the PDF
    let mut pdf = String::new();
    pdf.push_str("%PDF-1.4\n");
    pdf.push_str("%âãÏÓ\n"); // Binary comment for PDF compatibility
    
    // Write objects and track offsets
    for obj in &objects {
        object_offsets.push(pdf.len());
        pdf.push_str(obj);
    }
    
    // Write cross-reference table
    let xref_offset = pdf.len();
    pdf.push_str("xref\n");
    pdf.push_str(&format!("0 {}\n", objects.len() + 1));
    pdf.push_str("0000000000 65535 f \n");
    for offset in object_offsets {
        pdf.push_str(&format!("{:010} 00000 n \n", offset));
    }
    
    // Write trailer
    pdf.push_str("trailer\n");
    pdf.push_str(&format!("<< /Size {} /Root 1 0 R >>\n", objects.len() + 1));
    pdf.push_str("startxref\n");
    pdf.push_str(&format!("{}\n", xref_offset));
    pdf.push_str("%%EOF\n");
    
    pdf
}

fn draw_line(x1: f32, y1: f32, x2: f32, y2: f32) -> String {
    format!("{} {} m {} {} l S\n", x1, y1, x2, y2)
}

fn create_page1_content() -> String {
    let mut content = String::new();
    
    // Set line width for horizontal lines
    content.push_str("0.5 w\n");
    
    content.push_str("BT\n");
    
    // Title: RESUME
    content.push_str("/F2 24 Tf\n");
    content.push_str("250 750 Td\n");
    content.push_str("(RESUME) Tj\n");
    
    // Name
    content.push_str("/F2 18 Tf\n");
    content.push_str("-170 -30 Td\n");
    content.push_str("(Veera Mohan S) Tj\n");
    
    // Contact Info
    content.push_str("/F1 11 Tf\n");
    content.push_str("0 -20 Td\n");
    content.push_str("(Email: mohan888g@gmail.com) Tj\n");
    content.push_str("0 -15 Td\n");
    content.push_str("(Phone: +91-9445100522) Tj\n");
    
    content.push_str("ET\n");
    
    // Draw line after contact info
    content.push_str(&draw_line(80.0, 675.0, 532.0, 675.0));
    
    content.push_str("BT\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("80 660 Td\n");
    
    // Professional Summary
    content.push_str("/F2 14 Tf\n");
    content.push_str("(Professional Summary) Tj\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("0 -20 Td\n");
    content.push_str("(Skilled DevOps engineer with 13 years of experience in designing, implementing, and) Tj\n");
    content.push_str("0 -15 Td\n");
    content.push_str("(managing DevOps pipelines. Proven ability to automate infrastructure provisioning,) Tj\n");
    content.push_str("0 -15 Td\n");
    content.push_str("(configuration management, and application deployment. Passionate about continuous) Tj\n");
    content.push_str("0 -15 Td\n");
    content.push_str("(improvement, driving innovation, and delivering scalable solutions in DevOps environments.) Tj\n");
    
    content.push_str("ET\n");
    
    // Draw line after Professional Summary
    content.push_str(&draw_line(80.0, 568.0, 532.0, 568.0));
    
    content.push_str("BT\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("80 553 Td\n");
    
    // Skill Set
    content.push_str("/F2 14 Tf\n");
    content.push_str("(Skill Set) Tj\n");
    content.push_str("/F1 11 Tf\n");
    
    let skills = vec![
        "Languages: Shell Scripting, PowerShell, Python, Golang",
        "CI Tools: Jenkins",
        "Container Technologies: Docker, Kubernetes",
        "Configuration Management Tools: Ansible, AWX GUI",
        "Cloud Technologies: AWS, Terraform",
        "Visualization Technologies: Grafana",
        "Log Analyzing/Reporting Tools: ELK Stack \\(Elasticsearch, Logstash, Kibana\\)",
        "Web Servers: Apache, Nginx",
        "Database Administration: MySQL, MongoDB, Cassandra",
        "Monitoring Tools: Prometheus, Zabbix",
    ];
    
    for skill in skills {
        content.push_str("0 -18 Td\n");
        content.push_str(&format!("(\\225 {}) Tj\n", skill));
    }
    
    content.push_str("ET\n");
    
    // Draw line after Skill Set
    content.push_str(&draw_line(80.0, 345.0, 532.0, 345.0));
    
    content.push_str("BT\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("80 330 Td\n");
    
    // Experience Details
    content.push_str("/F2 14 Tf\n");
    content.push_str("(Experience Details) Tj\n");
    
    // Job 1
    content.push_str("/F2 12 Tf\n");
    content.push_str("0 -25 Td\n");
    content.push_str("(Software Developer) Tj\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("0 -18 Td\n");
    content.push_str("(Lumine Software Solutions \\(Motive\\) India Pvt Ltd \\226 Jun 2024 - till date) Tj\n");
    
    let job1_points = vec![
        "Migrated from gerrit to gitlab for SCM.",
        "Built minimalistic docker images for rabbitmq, kafka, redis and mariadb from",
        "  opensource projects.",
        "Integrated JIRA-XRAY and Jenkins to automate the export of Cucumber reports,",
        "  improving reporting accuracy.",
        "Developed automated scripts for build deployment and system maintenance,",
        "  improving deployment speed.",
    ];
    
    for point in job1_points {
        content.push_str("0 -15 Td\n");
        content.push_str(&format!("(\\225 {}) Tj\n", point));
    }
    
    content.push_str("ET\n");
    content
}

fn create_page2_content() -> String {
    let mut content = String::new();
    content.push_str("0.5 w\n");
    content.push_str("BT\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("80 750 Td\n");
    
    // Job 2 - Nokia Networks
    content.push_str("/F2 12 Tf\n");
    content.push_str("(Software Developer) Tj\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("0 -18 Td\n");
    content.push_str("(Nokia Networks \\226 Jan 2022 to Jun 2024) Tj\n");
    
    let job2_points = vec![
        "Identified and resolved build errors, reducing system downtime by implementing",
        "  automated alerts and diagnostics scripts for faster error resolution.",
        "Deployed and managed Kubernetes clusters in on-prem and AWS EKS, resulting in a",
        "  20% increase in resource utilization efficiency.",
        "Developed and deployed custom Keycloak plugins for event-driven email",
        "  notifications.",
        "Automated AWS infrastructure components using Terraform and Python, reducing",
        "  provisioning time and minimizing human error in deployments.",
        "Implemented AWS security scans using CloudTrail and Qualys Scan tools, reducing",
        "  security vulnerabilities through proactive monitoring.",
        "Configured CloudWatch alarms and notifications for EC2 hosts, reducing response",
        "  time to system failures.",
        "Performed code quality checks using SonarQube and automated report uploads to",
        "  Artifactory, improving code reliability.",
        "Developed and implemented Kubernetes Admission webhooks, enhancing cluster",
        "  security and compliance with organizational standards.",
        "Successfully implemented MULTUS with SR-IOV and conducted a POC for",
        "  Crossplane, enhancing network flexibility.",
    ];
    
    for point in job2_points {
        content.push_str("0 -15 Td\n");
        content.push_str(&format!("(\\225 {}) Tj\n", point));
    }
    
    // Job 3 - Deloitte
    content.push_str("/F2 12 Tf\n");
    content.push_str("0 -25 Td\n");
    content.push_str("(Senior Solution Delivery Lead) Tj\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("0 -18 Td\n");
    content.push_str("(Deloitte and Touche \\226 Jul 2021 to Jan 2022) Tj\n");
    
    let job3_points = vec![
        "Provisioned granular access controls within the IAM environment, improving security",
        "  posture.",
        "Audited enterprise service and human account logins, identifying and resolving 15+",
        "  potential security vulnerabilities, enhancing system security.",
        "Automated report generation for account failures, reducing manual reporting time and",
        "  improving the accuracy of failure tracking.",
        "Developed and deployed Bash/Python automation scripts, streamlining repetitive",
        "  tasks, resulting in faster troubleshooting.",
    ];
    
    for point in job3_points {
        content.push_str("0 -15 Td\n");
        content.push_str(&format!("(\\225 {}) Tj\n", point));
    }
    
    // Job 4 - Siqsess
    content.push_str("/F2 12 Tf\n");
    content.push_str("0 -25 Td\n");
    content.push_str("(Lead Analyst) Tj\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("0 -18 Td\n");
    content.push_str("(Siqsess Technology Pvt Ltd \\226 Jun 2020 to Jun 2021) Tj\n");
    
    let job4_points = vec![
        "Deployed and optimized Kubernetes clusters to meet specific application",
        "  requirements, improving in application performance and scalability.",
        "Configured OAuth-OIDC access for users and applications in Keycloak, improving",
        "  authentication efficiency and reducing unauthorized access.",
        "Automated backup and configuration processes for network routers and switches",
        "  using Ansible AWX, enhancing network reliability.",
        "Developed Python-pandas scripts to automate monthly report generation and",
        "  increasing data accuracy.",
        "Automated and customized alerts for routers and switches in ServiceNow, reducing",
        "  response time to network issues and improving uptime.",
    ];
    
    for point in job4_points {
        content.push_str("0 -15 Td\n");
        content.push_str(&format!("(\\225 {}) Tj\n", point));
    }
    
    content.push_str("ET\n");
    content
}

fn create_page3_content() -> String {
    let mut content = String::new();
    content.push_str("0.5 w\n");
    content.push_str("BT\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("80 750 Td\n");
    
    let job4_cont = vec![
        "Provisioned resources using Terraform in OpenStack on-prem, enhancing",
        "  infrastructure scalability and reducing deployment time.",
    ];
    
    for point in job4_cont {
        content.push_str(&format!("(\\225 {}) Tj\n", point));
        content.push_str("0 -15 Td\n");
    }
    
    // Job 5 - Mphasis
    content.push_str("/F2 12 Tf\n");
    content.push_str("0 -10 Td\n");
    content.push_str("(Infrastructure Lead Analyst) Tj\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("0 -18 Td\n");
    content.push_str("(Mphasis Ltd \\226 May 2017 to Jun 2020) Tj\n");
    
    let job5_points = vec![
        "Secured UNIX accounts and abstracted critical information using Centrify, improving",
        "  system security.",
        "Managed privileged access in Centrify for change deployments, reducing downtime",
        "  during deployments and improving access control.",
        "Defined and implemented Centrify roles with custom command groups, streamlining",
        "  role-based access controls and improving system administration efficiency.",
        "Developed custom Perl scripts to manage dormant and inactive accounts,",
        "  automating clean-up.",
        "Automated ServiceNow ticket processing using PowerShell, reducing ticket",
        "  resolution time and improving workflow efficiency.",
        "Managed Kubernetes clusters and CI/CD pipelines, minimising deployment errors",
        "  and increasing project delivery speed.",
    ];
    
    for point in job5_points {
        content.push_str("0 -15 Td\n");
        content.push_str(&format!("(\\225 {}) Tj\n", point));
    }
    
    // Job 6 - Matrimony.com
    content.push_str("/F2 12 Tf\n");
    content.push_str("0 -25 Td\n");
    content.push_str("(Senior System Engineer) Tj\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("0 -18 Td\n");
    content.push_str("(Matrimony.com Pvt Ltd \\226 Jul 2011 to May 2017) Tj\n");
    
    let job6_points = vec![
        "Automated business-critical tasks using Bash and PowerShell.",
        "Managed resource allocation and authentication using LDAP, improving access",
        "  control efficiency.",
        "Deployed and managed production and development VMs using VMware and Xen,",
        "  improving system stability.",
        "Developed and deployed Ansible scripts for software configuration, reducing",
        "  configuration errors and improving system consistency.",
        "Deployed containerized applications in Docker, reducing deployment time and",
        "  improving scalability.",
        "Automated image cropping tasks for a Windows application using PowerShell and",
        "  Python, improving processing speed.",
        "Generated automated system reports using WMI, PowerShell, and the ELK stack,",
        "  improving reporting accuracy.",
        "Installed, configured, and maintained MySQL databases, ensuring high availability",
        "  and reducing downtime by implementing a robust backup strategy.",
        "Automated user inclusion into Active Directory groups using PowerShell, streamlining",
        "  user management.",
        "Tuned kernel parameters to meet application needs, improving system performance",
        "  and minimising application response time.",
    ];
    
    for point in job6_points {
        content.push_str("0 -15 Td\n");
        content.push_str(&format!("(\\225 {}) Tj\n", point));
    }
    
    content.push_str("ET\n");
    content
}

fn create_page4_content() -> String {
    let mut content = String::new();
    content.push_str("0.5 w\n");
    
    // Draw line at top
    content.push_str(&draw_line(80.0, 760.0, 532.0, 760.0));
    
    content.push_str("BT\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("80 740 Td\n");
    
    // Educational Details
    content.push_str("/F2 14 Tf\n");
    content.push_str("(Educational Details) Tj\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("0 -20 Td\n");
    content.push_str("(\\225 Bachelor of Engineering in Computer Science - Vickram College of Engineering,) Tj\n");
    content.push_str("0 -15 Td\n");
    content.push_str("(  2010) Tj\n");
    content.push_str("0 -15 Td\n");
    content.push_str("(\\225 Diploma in Computer Engineering - Kalasalingam Polytechnic College, 2006) Tj\n");
    
    content.push_str("ET\n");
    
    // Draw line after Educational Details
    content.push_str(&draw_line(80.0, 665.0, 532.0, 665.0));
    
    content.push_str("BT\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("80 650 Td\n");
    
    // Personal Details
    content.push_str("/F2 14 Tf\n");
    content.push_str("(PERSONAL DETAILS) Tj\n");
    content.push_str("/F1 11 Tf\n");
    content.push_str("0 -20 Td\n");
    content.push_str("(Address: 103, New Chitrambalam Layout, Ponni Nagar, Pappanaicken Palayam, Coimbatore) Tj\n");
    content.push_str("0 -15 Td\n");
    content.push_str("(DOB : 29-10-1986) Tj\n");
    
    content.push_str("0 -30 Td\n");
    content.push_str("(I hereby declare that the above statements are true to the best of my knowledge and) Tj\n");
    content.push_str("0 -15 Td\n");
    content.push_str("(I would work with the best of all my will and enthusiasm for the betterment of the concern.) Tj\n");
    
    content.push_str("0 -40 Td\n");
    content.push_str("(Date: 17\\22612\\2262025) Tj\n");
    content.push_str("320 0 Td\n");
    content.push_str("(Signature) Tj\n");
    content.push_str("-320 -15 Td\n");
    content.push_str("(Place: Bangalore) Tj\n");
    
    content.push_str("ET\n");
    content
}
