// SPDX-License-Identifier: MIT
//! Real component fixtures for the six representative gallery entries.

use floom_core::{Axis, WidgetAny};
use floom_core_theme::theme::MultiTheme;
use floom_cupertino::widgets::{
    button::CupertinoButton, card::CupertinoCard, checkbox::CupertinoCheckbox, list::CupertinoList,
    text::CupertinoText, text_field::CupertinoTextField,
};
use floom_fluent::widgets::{
    button::FluentButton, card::FluentCard, checkbox::FluentCheckbox, list::FluentList,
    text::FluentText, text_field::FluentTextField,
};
use floom_material::widgets::{
    button::MdButton, card::MdCard, checkbox::MdCheckbox, list::MdList, text::MaterialText,
    text_field::MdTextField,
};
use floom_widgets::Stack;

use crate::catalog::{DesignSystemChoice, PreviewValues};

fn card_body(
    design_system: DesignSystemChoice,
    theme: &MultiTheme,
    title: String,
    body: String,
) -> Box<dyn WidgetAny> {
    let theme_title = theme.clone();
    let theme_body = theme.clone();
    Box::new(
        Stack::new(Axis::Vertical)
            .gap(8.0)
            .push(move || text_widget(design_system, &theme_title, title.clone()))
            .push(move || text_widget(design_system, &theme_body, body.clone())),
    )
}

fn text_widget(
    design_system: DesignSystemChoice,
    theme: &MultiTheme,
    content: String,
) -> Box<dyn WidgetAny> {
    match design_system {
        DesignSystemChoice::Material => {
            Box::new(MaterialText::new(content).with_theme(theme.clone()).view())
        }
        DesignSystemChoice::Cupertino => {
            Box::new(CupertinoText::new(content).with_theme(theme.clone()).view())
        }
        DesignSystemChoice::Fluent => {
            Box::new(FluentText::new(content).with_theme(theme.clone()).view())
        }
    }
}

pub(crate) fn button(
    values: &PreviewValues,
    design_system: DesignSystemChoice,
    theme: &MultiTheme,
) -> Box<dyn WidgetAny> {
    let label = values.text("label", "Save document");
    let disabled = values.flag("disabled", false);
    match design_system {
        DesignSystemChoice::Material => Box::new(
            MdButton::new()
                .label(label)
                .disabled(disabled)
                .with_theme(theme.clone())
                .view(),
        ),
        DesignSystemChoice::Cupertino => Box::new(
            CupertinoButton::new()
                .label(label)
                .disabled(disabled)
                .with_theme(theme.clone())
                .view(),
        ),
        DesignSystemChoice::Fluent => Box::new(
            FluentButton::new()
                .label(label)
                .disabled(disabled)
                .with_theme(theme.clone())
                .view(),
        ),
    }
}

pub(crate) fn text(
    values: &PreviewValues,
    design_system: DesignSystemChoice,
    theme: &MultiTheme,
) -> Box<dyn WidgetAny> {
    text_widget(
        design_system,
        theme,
        values.text("content", "A themed paragraph that updates as you type."),
    )
}

pub(crate) fn text_input(
    values: &PreviewValues,
    design_system: DesignSystemChoice,
    theme: &MultiTheme,
) -> Box<dyn WidgetAny> {
    let placeholder = values.text("placeholder", "Email address");
    let value = values.text("value", "ada@example.com");
    let disabled = values.flag("disabled", false);
    match design_system {
        DesignSystemChoice::Material => Box::new(
            MdTextField::new()
                .placeholder(placeholder)
                .value(value)
                .disabled(disabled)
                .with_theme(theme.clone())
                .view(),
        ),
        DesignSystemChoice::Cupertino => Box::new(
            CupertinoTextField::new()
                .placeholder(placeholder)
                .value(value)
                .disabled(disabled)
                .with_theme(theme.clone())
                .view(),
        ),
        DesignSystemChoice::Fluent => Box::new(
            FluentTextField::new()
                .placeholder(placeholder)
                .value(value)
                .disabled(disabled)
                .with_theme(theme.clone())
                .view(),
        ),
    }
}

pub(crate) fn checkbox(
    values: &PreviewValues,
    design_system: DesignSystemChoice,
    theme: &MultiTheme,
) -> Box<dyn WidgetAny> {
    let label = values.text("label", "Enable notifications");
    let checked = values.flag("checked", true);
    let disabled = values.flag("disabled", false);
    match design_system {
        DesignSystemChoice::Material => Box::new(
            MdCheckbox::new(label)
                .checked(checked)
                .disabled(disabled)
                .with_theme(theme.clone())
                .view(),
        ),
        DesignSystemChoice::Cupertino => Box::new(
            CupertinoCheckbox::new(label)
                .checked(checked)
                .disabled(disabled)
                .with_theme(theme.clone())
                .view(),
        ),
        DesignSystemChoice::Fluent => Box::new(
            FluentCheckbox::new(label)
                .checked(checked)
                .disabled(disabled)
                .with_theme(theme.clone())
                .view(),
        ),
    }
}

pub(crate) fn card(
    values: &PreviewValues,
    design_system: DesignSystemChoice,
    theme: &MultiTheme,
) -> Box<dyn WidgetAny> {
    let title = values.text("title", "Release ready");
    let body = values.text("body", "All checks passed on the reference renderer.");
    let elevation = values
        .text("elevation", "2")
        .parse::<u8>()
        .unwrap_or(2)
        .min(5);
    match design_system {
        DesignSystemChoice::Material => {
            let card = MdCard::new()
                .elevation(elevation)
                .with_theme(theme.clone())
                .surface();
            let theme_child = theme.clone();
            let title_child = title.clone();
            let body_child = body.clone();
            Box::new(card.push(move || {
                card_body(
                    design_system,
                    &theme_child,
                    title_child.clone(),
                    body_child.clone(),
                )
            }))
        }
        DesignSystemChoice::Cupertino => {
            let theme_child = theme.clone();
            let title_child = title.clone();
            let body_child = body.clone();
            Box::new(
                CupertinoCard::new()
                    .elevation(elevation)
                    .child(move || {
                        card_body(
                            design_system,
                            &theme_child,
                            title_child.clone(),
                            body_child.clone(),
                        )
                    })
                    .with_theme(theme.clone())
                    .view(),
            )
        }
        DesignSystemChoice::Fluent => {
            let theme_child = theme.clone();
            let title_child = title.clone();
            let body_child = body.clone();
            Box::new(
                FluentCard::new()
                    .elevation(elevation)
                    .child(move || {
                        card_body(
                            design_system,
                            &theme_child,
                            title_child.clone(),
                            body_child.clone(),
                        )
                    })
                    .with_theme(theme.clone())
                    .view(),
            )
        }
    }
}

pub(crate) fn list(
    values: &PreviewValues,
    design_system: DesignSystemChoice,
    theme: &MultiTheme,
) -> Box<dyn WidgetAny> {
    let items: Vec<String> = values
        .text("items", "Inbox, Drafts, Sent")
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect();
    match design_system {
        DesignSystemChoice::Material => {
            let mut list = MdList::new().with_theme(theme.clone());
            for item in items {
                list = list.item(item, || {});
            }
            Box::new(list.view())
        }
        DesignSystemChoice::Cupertino => {
            let mut list = CupertinoList::new().with_theme(theme.clone());
            for item in items {
                list = list.item(item, || {});
            }
            Box::new(list.view())
        }
        DesignSystemChoice::Fluent => {
            let mut list = FluentList::new().with_theme(theme.clone());
            for item in items {
                list = list.item(item, || {});
            }
            Box::new(list.view())
        }
    }
}
