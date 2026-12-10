use app::mail::{Brand, Notice};
use app::support::branding::{self, Branding};
use app::support::settings;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn emails_carry_the_company_branding(_app: Application) -> laravel::Result<()> {
    let mut company = settings::get().await?;
    company.company_name = "Nimbus Hosting".into();
    company.company_address = "1 Cloud Way, Dublin".into();
    settings::put(&company).await?;
    branding::put(&Branding {
        logo: Some("branding/logo.png".into()),
        show_name: false,
        primary_color: "#0ea5e9".into(),
        tagline: "Hosting with a silver lining.".into(),
        ..Branding::default()
    })
    .await?;

    let notice = Notice {
        brand: Brand::current().await?,
        ..Notice::new("Invoice INV-1001")
            .detail("Amount due", "$10.00")
            .action("Pay now", "https://example.com/pay")
    };
    let email = mail::render(notice)?;
    let html = email.html().expect("an HTML body");

    assert!(html.contains("/storage/branding/logo.png"), "logo missing");
    assert!(html.contains("background-color: #0ea5e9"), "brand colour missing");
    assert!(html.contains("1 Cloud Way, Dublin"));
    assert!(html.contains("Hosting with a silver lining."));
    assert!(
        !html.contains(">Nimbus Hosting</td>"),
        "name should be hidden when the logo has it"
    );
    assert!(email.text().expect("a text body").contains("Pay now"));

    Ok(())
}

#[laravel::test]
async fn light_brand_colours_get_dark_button_text(_app: Application) -> laravel::Result<()> {
    branding::put(&Branding {
        primary_color: "#fde047".into(),
        ..Branding::default()
    })
    .await?;

    let brand = Brand::current().await?;

    assert_eq!(brand.button_text, "#14112b");
    assert!(brand.show_name);

    Ok(())
}

#[laravel::test]
async fn notices_render_markdown_paragraphs(_app: Application) -> laravel::Result<()> {
    let notice = Notice::new("Your hosting is ready")
        .line("Plain <b>text</b> stays text.")
        .markdown(
            "**Log in** at [the panel](https://panel.example.com).\n\n- Change your password<script>x()</script>",
        );
    let email = mail::render(notice)?;
    let html = email.html().expect("an HTML body");
    let text = email.text().expect("a text body");

    assert!(html.contains("Plain &lt;b&gt;text&lt;/b&gt; stays text."), "{html}");
    assert!(html.contains("<strong>Log in</strong>"), "{html}");
    assert!(html.contains("<li>Change your password</li>"), "{html}");
    assert!(!html.contains("<script>"));
    assert!(
        text.contains("Log in at https://panel.example.com the panel."),
        "{text}"
    );

    Ok(())
}
