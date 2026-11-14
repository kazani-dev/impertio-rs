// SPDX-FileCopyrightText: 2024-2026 Ohin "Kazani" Taylor <kazani@kazani.dev>
// SPDX-License-Identifier: AGPL-3.0-or-later

#[derive(Clone, Debug)]
pub enum Metadata {
    Article {
        title: String,
        description: Option<String>,
        author: Option<String>,
        tags: Vec<String>,

        modified: chrono::DateTime<chrono::Utc>,

        url: String,
        filename: String,
    },
    Image {
        url: String,
    },
}
