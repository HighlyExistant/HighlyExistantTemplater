use hetemp::template::TemplateCommand;

fn main() {
    let s = std::fs::read_to_string("template.xml").unwrap();
    let template = TemplateCommand::List(
        vec![
            TemplateCommand::Dir { name: "src1".to_string(), list: vec![] },
            TemplateCommand::Dir { name: "build1".to_string(), list: vec![] }
        ]
    );
    println!("{}", serde_xml_rs::to_string(&template).unwrap());
    let template: TemplateCommand = serde_xml_rs::from_str(&s).unwrap();
    template.run().unwrap();
}
