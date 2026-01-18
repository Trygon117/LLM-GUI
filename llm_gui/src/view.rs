use iced::widget::{button, column, scrollable, text, text_input, row, container, slider, checkbox, vertical_space};
use iced::{Element, Length, Theme, Color, Border};
use crate::types::{LLMGui, Message, ParameterValue};

pub fn view(state: &LLMGui) -> Element<Message> {
    // --- Left Column: Chat ---
    let history = scrollable(
        column(
            state.chat_history.iter().map(|msg| text(msg).into())
        ).spacing(10)
    )
    .height(Length::Fill);

    let input_area = row![
        text_input("Type a prompt...", &state.input_value)
            .on_input(Message::InputChanged)
            .on_submit(Message::SendPressed),
        button("Send").on_press(Message::SendPressed)
    ].spacing(10);

    let chat_column = column![history, input_area]
        .spacing(20).padding(20)
        .width(Length::FillPortion(3));

    // --- Right Column: Controls & Metrics ---
    let mut controls_list = column![text("Configuration").size(20)].spacing(15);

    // 1. Dynamic Settings
    for def in &state.param_defs {
        let current_val = state.param_values.get(&def.name);
        
        let widget: Element<Message> = match (def.widget_type.as_str(), current_val) {
            ("toggle", Some(ParameterValue::Bool(val))) => {
                checkbox(def.label.as_str(), *val)
                    .on_toggle(move |new_val| Message::BoolParamChanged(def.name.clone(), new_val))
                    .into()
            },
            ("text", Some(ParameterValue::Text(val))) => {
                column![
                    text(&def.label),
                    text_input("", val).on_input(move |new_val| Message::TextParamChanged(def.name.clone(), new_val))
                ].spacing(5).into()
            },
            // Default to Slider
            (_, val_opt) => {
                let val = match val_opt {
                    Some(ParameterValue::Float(v)) => *v,
                    _ => def.float_value,
                };
                column![
                    row![text(&def.label), text(format!("{:.2}", val)).size(12)].spacing(10),
                    slider(def.min..=def.max, val, move |new_val| Message::FloatParamChanged(def.name.clone(), new_val))
                        .step(def.step)
                ].spacing(5).into()
            }
        };
        controls_list = controls_list.push(widget);
    }

    // Update Button
    controls_list = controls_list.push(vertical_space().height(10));
    controls_list = controls_list.push(
        button("Update Model Parameters").on_press(Message::UpdateConfigPressed).width(Length::Fill)
    );

    // 2. Dynamic Metrics Area
    controls_list = controls_list.push(vertical_space().height(30));
    controls_list = controls_list.push(text("Live Metrics").size(20));

    let mut metrics_content = column![].spacing(5);
    
    if state.metrics.is_empty() {
        // FIX: Use full path 'iced::widget::text::Style' to avoid import conflict
        metrics_content = metrics_content.push(
            text("Waiting for stream...")
                .size(12)
                .style(|theme: &Theme| iced::widget::text::Style { 
                    color: Some(Color { a: 0.5, ..theme.palette().text }),
                    ..Default::default()
                })
        );
    } else {
        // Sort keys for stable rendering
        let mut keys: Vec<&String> = state.metrics.keys().collect();
        keys.sort();
        
        for key in keys {
            if let Some(val) = state.metrics.get(key) {
                metrics_content = metrics_content.push(
                    row![
                        text(key).width(Length::Fill),
                        text(val).style(|theme: &Theme| iced::widget::text::Style { 
                            color: Some(theme.palette().primary),
                            ..Default::default()
                        })
                    ]
                );
            }
        }
    }

    let metrics_box = container(metrics_content)
        .padding(10)
        .style(|theme: &Theme| container::Style {
            background: Some(theme.palette().background.into()),
            border: Border {
                width: 1.0,
                color: Color { a: 0.2, ..theme.palette().text }, // Dim border
                radius: 5.0.into(),
            },
            ..Default::default()
        });
        
    controls_list = controls_list.push(metrics_box);

    let controls_column = scrollable(controls_list.padding(20))
        .width(Length::FillPortion(1));

    // --- Assembly ---
    let main_row = row![chat_column, controls_column];
    
    let status_bar = container(text(&state.status_message).size(12))
        .padding(5)
        .style(|theme: &Theme| container::Style {
            text_color: Some(theme.palette().text),
            background: Some(theme.palette().background.into()),
            ..Default::default()
        });

    column![main_row, status_bar].into()
}