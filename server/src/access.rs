//! What a member who may only check off can change on a card (the same "Check off" level as the app's
//! People on this board, src-tauri/src/people.rs): comments on any card, and on the cards assigned to
//! them, the status and checklist ticks. Everything else stays as the server has it.

use serde_json::Value;

fn names(v: &Value) -> Vec<&str> {
    v.as_array().into_iter().flatten().filter_map(|x| x.as_str()).collect()
}

/// `old` with the changes from `new` that `person` (their display name) may make as a checker.
pub fn merge_check(old: &Value, new: &Value, person: &str) -> Value {
    let mut c = old.clone();
    if names(&old["assignees"]).contains(&person) {
        for key in ["progress", "completedAt"] {
            c[key] = new[key].clone();
        }
        if let Some(items) = c["checklist"].as_array_mut() {
            for item in items {
                let done = new["checklist"].as_array().into_iter().flatten().find(|x| x["id"] == item["id"]).map(|x| x["done"].clone());
                if let Some(done) = done {
                    item["done"] = done;
                }
            }
        }
    }
    // New comments only: never changing or removing anyone's.
    let known: Vec<&Value> = old["comments"].as_array().into_iter().flatten().map(|x| &x["id"]).collect();
    let added: Vec<Value> = new["comments"].as_array().into_iter().flatten().filter(|x| x["id"].is_string() && !known.contains(&&x["id"])).cloned().collect();
    if !added.is_empty() {
        let mut all = added;
        all.extend(old["comments"].as_array().cloned().unwrap_or_default());
        c["comments"] = Value::Array(all);
    }
    if c != *old {
        for key in ["activity", "updatedAt"] {
            if new.get(key).is_some() {
                c[key] = new[key].clone();
            }
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn checkers_tick_their_own_cards_and_comment_anywhere() {
        let old = json!({ "id": "c", "title": "Bins", "assignees": ["Sam"], "progress": "notStarted",
            "checklist": [{ "id": "i", "text": "Out", "done": false }], "comments": [{ "id": "a", "text": "hi" }] });
        let mut new = old.clone();
        new["title"] = json!("Renamed");
        new["progress"] = json!("completed");
        new["checklist"][0]["done"] = json!(true);
        new["checklist"][0]["text"] = json!("Changed");
        new["comments"] = json!([{ "id": "b", "text": "done" }, { "id": "a", "text": "edited" }]);
        let m = merge_check(&old, &new, "Sam");
        assert_eq!(m["title"], "Bins");
        assert_eq!(m["progress"], "completed");
        assert_eq!(m["checklist"][0]["done"], true);
        assert_eq!(m["checklist"][0]["text"], "Out");
        assert_eq!(m["comments"], json!([{ "id": "b", "text": "done" }, { "id": "a", "text": "hi" }]));
        // Someone else's card: comments only.
        let theirs = merge_check(&old, &new, "Alex");
        assert_eq!(theirs["progress"], "notStarted");
        assert_eq!(theirs["comments"][0]["id"], "b");
    }
}
