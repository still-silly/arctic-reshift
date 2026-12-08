use gumdrop::Options;
use indicatif::ProgressBar;
use log::{LevelFilter, info, warn};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: Deserializer<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

fn deserialize_null_deleted<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(Option::<String>::deserialize(deserializer)?.unwrap_or_else(default_deleted))
}

fn deserialize_null_ratio<'de, D>(deserializer: D) -> Result<f32, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(Option::<f32>::deserialize(deserializer)?.unwrap_or_else(default_ratio))
}

#[derive(Debug, Deserialize)]
pub struct RedditComment {
    #[serde(default)]
    pub archived: Option<bool>,
    #[serde(default = "default_deleted", deserialize_with = "deserialize_null_deleted")]
    pub author: String,
    #[serde(default)]
    pub author_flair_css_class: Option<String>,
    #[serde(default)]
    pub author_flair_text: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub body: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub controversiality: i64,
    pub created_utc: f64,
    #[serde(default)]
    pub distinguished: Option<String>,
    #[serde(default)]
    pub downs: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub edited: EditedField,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub gilded: i64,
    pub id: String,
    #[serde(default)]
    pub is_submitter: Option<bool>,
    pub link_id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub name: String,
    pub parent_id: String,
    #[serde(default)]
    pub removal_reason: Option<String>,
    #[serde(default)]
    pub retrieved_on: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub score: i32,
    #[serde(default)]
    pub score_hidden: Option<bool>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub stickied: bool,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub subreddit: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub subreddit_id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub ups: i64,
    #[serde(default)]
    pub permalink: Option<String>,
}

fn default_deleted() -> String {
    "[deleted]".to_owned()
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy, Default)]
#[serde(untagged)]
pub enum EditedField {
    #[default]
    None,
    Bool(bool),
    Timestamp(f64),
}

#[derive(Debug, Deserialize)]
pub struct RedditPost {
    #[serde(default)]
    pub archived: Option<bool>,
    #[serde(default = "default_deleted", deserialize_with = "deserialize_null_deleted")]
    pub author: String,
    #[serde(default)]
    pub author_flair_css_class: Option<String>,
    #[serde(default)]
    pub author_flair_text: Option<String>,
    #[serde(default)]
    pub created: Option<f64>,
    pub created_utc: f64,
    #[serde(default)]
    pub distinguished: Option<String>,
    #[serde(default)]
    pub domain: Option<String>,
    #[serde(default)]
    pub downs: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub edited: EditedField,
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub from_id: Option<String>,
    #[serde(default)]
    pub from_kind: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub gilded: i64,
    #[serde(default)]
    pub hide_score: Option<bool>,
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub is_self: bool,
    #[serde(default)]
    pub link_flair_css_class: Option<String>,
    #[serde(default)]
    pub link_flair_text: Option<String>,
    #[serde(default)]
    pub locked: Option<bool>,
    #[serde(default)]
    pub media: Option<serde_json::Value>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub media_embed: HashMap<String, serde_json::Value>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub num_comments: i32,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub over_18: bool,
    pub permalink: String,
    #[serde(default)]
    pub quarantine: Option<bool>,
    #[serde(default)]
    pub retrieved_on: Option<i64>,
    #[serde(default)]
    pub saved: Option<bool>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub score: i32,
    #[serde(default)]
    pub secure_media: Option<serde_json::Value>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub secure_media_embed: HashMap<String, serde_json::Value>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub selftext: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub spoiler: bool,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub stickied: bool,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub subreddit: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub subreddit_id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub thumbnail: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub title: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub ups: i64,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub url: String,
    #[serde(default = "default_ratio", deserialize_with = "deserialize_null_ratio")]
    pub upvote_ratio: f32,
}

fn default_ratio() -> f32 {
    1.0
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RedditPostArchive {
    pub title: String,
    pub name: String,
    pub url: String,
    pub selftext: String,
    pub score: i32,
    pub upvote_ratio: f32,
    pub permalink: String,
    pub id: String,
    pub author: String,
    pub link_flair_text: Option<String>,
    pub num_comments: i32,
    pub over_18: bool,
    pub spoiler: bool,
    pub pinned: bool,
    pub locked: bool,
    pub distinguished: Option<String>,
    pub created_utc: f64,
    pub comments: Vec<RedditCommentArchive>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RedditCommentArchive {
    pub author: String,
    pub id: String,
    pub score: i32,
    pub subreddit: String,
    pub author_flair: Option<String>,
    pub submission: String,
    pub stickied: bool,
    pub body: String,
    pub is_submitter: bool,
    pub distinguished: Option<String>,
    pub created_utc: f64,
    pub parent_id: String,
    pub replies: Vec<RedditCommentArchive>,
}

#[derive(Debug, Options)]
struct CommandOptions {
    #[options(help = "print help message")]
    help: bool,
    #[options(help = "be verbose")]
    verbose: bool,

    #[options(command)]
    command: Option<Command>,
}

#[derive(Debug, Options)]
enum Command {
    #[options(help = "convert arctic-shift subreddit archive into individual post archives")]
    Convert(ConvertOptions),
}

#[derive(Debug, Options)]
struct ConvertOptions {
    #[options(help = "comment jsonl path", required)]
    comment_jsonl_path: PathBuf,

    #[options(help = "post jsonl path", required)]
    post_jsonl_path: PathBuf,

    #[options(help = "output folder path", required)]
    output_path: PathBuf,

    #[options(help = "overwrite existing archive files")]
    overwrite_existing: bool,
}

fn main() -> std::io::Result<()> {
    let opts = CommandOptions::parse_args_default_or_exit();

    let mut builder = env_logger::Builder::new();
    if opts.verbose {
        builder.filter_level(LevelFilter::Debug);
    } else {
        builder.filter_level(LevelFilter::Info);
    }
    builder.init();

    if let Some(Command::Convert(ref convert_options)) = opts.command {
        fs::create_dir_all(&convert_options.output_path)?;

        info!("Loading comment archive...");
        let mut comments: HashMap<String, Vec<RedditComment>> = HashMap::new();
        let mut malformed_comments = 0usize;
        let file = File::open(&convert_options.comment_jsonl_path)?;
        let reader = BufReader::new(file);

        for (index, line) in reader.lines().enumerate() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            match serde_json::from_str::<RedditComment>(&line) {
                Ok(parsed) => {
                    let parent_key = parsed
                        .parent_id
                        .split('_')
                        .next_back()
                        .unwrap_or(&parsed.parent_id)
                        .to_owned();
                    comments.entry(parent_key).or_default().push(parsed);
                }
                Err(err) => {
                    malformed_comments += 1;
                    warn!(
                        "Skipping malformed comment on line {}: {}",
                        index + 1,
                        err
                    );
                }
            }
        }

        // Sort sibling comments deterministically by creation timestamp then ID.
        for children in comments.values_mut() {
            children.sort_by(|a, b| {
                a.created_utc
                    .total_cmp(&b.created_utc)
                    .then_with(|| a.id.cmp(&b.id))
            });
        }

        info!("Loading post archive...");
        let mut posts: HashMap<String, RedditPost> = HashMap::new();
        let mut malformed_posts = 0usize;
        let file = File::open(&convert_options.post_jsonl_path)?;
        let reader = BufReader::new(file);

        for (index, line) in reader.lines().enumerate() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            match serde_json::from_str::<RedditPost>(&line) {
                Ok(parsed) => {
                    posts.insert(parsed.id.clone(), parsed);
                }
                Err(err) => {
                    malformed_posts += 1;
                    warn!("Skipping malformed post on line {}: {}", index + 1, err);
                }
            }
        }

        let post_count = posts.len();
        let pb = ProgressBar::new(post_count as u64);
        info!(
            "Generating {} post archives (skipped {} malformed posts, {} malformed comments)...",
            post_count, malformed_posts, malformed_comments
        );

        let mut written = 0usize;
        let mut skipped = 0usize;

        for (_, orig_post) in posts {
            let post_id = orig_post.id.clone();
            let post_author = orig_post.author.clone();
            let mut output_file_path = convert_options.output_path.clone();
            output_file_path.push(&post_id);
            output_file_path.set_extension("json");

            if output_file_path.exists() && !convert_options.overwrite_existing {
                skipped += 1;
                pb.inc(1);
                continue;
            }

            let mut new_post = RedditPostArchive {
                title: orig_post.title,
                name: if orig_post.name.is_empty() {
                    format!("t3_{post_id}")
                } else {
                    orig_post.name
                },
                url: orig_post.url,
                selftext: orig_post.selftext,
                score: orig_post.score,
                upvote_ratio: orig_post.upvote_ratio,
                permalink: orig_post.permalink,
                id: post_id.clone(),
                author: post_author.clone(),
                link_flair_text: orig_post.link_flair_text,
                num_comments: orig_post.num_comments,
                over_18: orig_post.over_18,
                spoiler: orig_post.spoiler,
                pinned: orig_post.stickied,
                locked: orig_post
                    .locked
                    .unwrap_or_else(|| orig_post.quarantine.unwrap_or(false)),
                distinguished: orig_post.distinguished,
                created_utc: orig_post.created_utc,
                comments: Vec::new(),
            };

            if let Some(top_level_comments) = comments.get(&post_id) {
                for comment in top_level_comments {
                    new_post
                        .comments
                        .push(build_comment_tree(&comments, comment, &post_author));
                }
            }

            write_json_atomic(&output_file_path, &new_post)?;
            written += 1;
            pb.inc(1);
        }

        pb.finish();
        info!("Done: {} written, {} skipped existing", written, skipped);
    }

    Ok(())
}

fn write_json_atomic(path: &Path, post: &RedditPostArchive) -> std::io::Result<()> {
    let json_data = serde_json::to_string_pretty(post)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, json_data.as_bytes())?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}

fn build_comment_tree(
    comments: &HashMap<String, Vec<RedditComment>>,
    comment: &RedditComment,
    post_author: &str,
) -> RedditCommentArchive {
    let is_submitter = comment.is_submitter.unwrap_or_else(|| {
        comment.author != "[deleted]"
            && comment.author != "[removed]"
            && comment.author == post_author
    });
    let mut archived = RedditCommentArchive {
        author: comment.author.to_owned(),
        id: comment.id.to_owned(),
        score: comment.score,
        subreddit: comment.subreddit.to_owned(),
        author_flair: comment.author_flair_text.to_owned(),
        submission: comment.link_id.to_owned(),
        stickied: comment.stickied,
        body: comment.body.to_owned(),
        is_submitter,
        distinguished: comment.distinguished.to_owned(),
        created_utc: comment.created_utc,
        parent_id: comment.parent_id.to_owned(),
        replies: Vec::new(),
    };

    if let Some(children) = comments.get(&comment.id) {
        for child in children {
            archived
                .replies
                .push(build_comment_tree(comments, child, post_author));
        }
    }

    archived
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_arctic_shift_post_and_comment() {
        let post_line = r#"{"id":"abc12","author":"alice","created_utc":1700000000,"permalink":"/r/test/comments/abc12/hi/","title":"Hi","selftext":"Body","url":"https://example.com","thumbnail":null,"score":5,"num_comments":1,"over_18":true,"spoiler":false,"stickied":false,"locked":true}"#;
        let post: RedditPost = serde_json::from_str(post_line).unwrap();
        assert_eq!(post.id, "abc12");
        assert_eq!(post.locked, Some(true));
        assert_eq!(post.thumbnail, "");

        let comment_line = r#"{"id":"c1","author":"alice","body":"op reply","created_utc":1700000010,"link_id":"t3_abc12","parent_id":"t3_abc12","score":2,"subreddit":"test"}"#;
        let comment: RedditComment = serde_json::from_str(comment_line).unwrap();
        let mut map = HashMap::new();
        map.insert("abc12".to_string(), vec![comment]);
        let tree = build_comment_tree(&map, &map["abc12"][0], &post.author);
        assert!(tree.is_submitter);
    }
}
