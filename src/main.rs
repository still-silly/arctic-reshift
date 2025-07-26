use gumdrop::Options;
use indicatif::ProgressBar;
use log::{LevelFilter, info};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

// Source format structs
#[derive(Debug, Deserialize)]
pub struct RedditComment {
    pub archived: Option<bool>,
    pub author: String,
    pub author_flair_css_class: Option<String>,
    pub author_flair_text: Option<String>,
    pub body: String,
    pub controversiality: i64,
    pub created_utc: i64,
    pub distinguished: Option<String>,
    pub downs: Option<i64>,
    pub edited: EditedField,
    pub gilded: i64,
    pub id: String,
    pub link_id: String,
    pub name: String,
    pub parent_id: String,
    pub removal_reason: Option<String>,
    pub retrieved_on: Option<i64>,
    pub score: i32,
    pub score_hidden: Option<bool>,
    pub subreddit: String,
    pub subreddit_id: String,
    pub ups: i64,
    pub permalink: Option<String>, // This may be absent in some dumps
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy)]
#[serde(untagged)]
pub enum EditedField {
    Bool(bool),
    Timestamp(i64),
}

#[derive(Debug, Deserialize)]
pub struct RedditPost {
    pub archived: Option<bool>,
    pub author: String,
    pub author_flair_css_class: Option<String>,
    pub author_flair_text: Option<String>,
    pub created: Option<i64>,
    pub created_utc: i64,
    pub distinguished: Option<String>,
    pub domain: Option<String>,
    pub downs: Option<i64>,
    pub edited: EditedField,
    pub from: Option<String>,
    pub from_id: Option<String>,
    pub from_kind: Option<String>,
    pub gilded: i64,
    pub hide_score: Option<bool>,
    pub id: String,
    pub is_self: bool,
    pub link_flair_css_class: Option<String>,
    pub link_flair_text: Option<String>,
    pub media: Option<serde_json::Value>, // can be null or an object
    pub media_embed: HashMap<String, serde_json::Value>, // usually an object, may be empty
    pub name: String,
    pub num_comments: i32,
    pub over_18: bool,
    pub permalink: String,
    pub quarantine: Option<bool>,
    pub retrieved_on: Option<i64>,
    pub saved: Option<bool>,
    pub score: i32,
    pub secure_media: Option<serde_json::Value>, // nullable or object
    pub secure_media_embed: HashMap<String, serde_json::Value>, // usually an object, may be empty
    pub selftext: String,
    pub spoiler: bool,
    pub stickied: bool,
    pub subreddit: String,
    pub subreddit_id: String,
    pub thumbnail: String,
    pub title: String,
    pub ups: i64,
    pub url: String,
    pub upvote_ratio: f32,
}

// Target format structs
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
    pub replies: Vec<RedditCommentArchive>, // Recursively nested replies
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
        info!("Loading comment archive...");

        let mut comments: HashMap<String, Vec<RedditComment>> = HashMap::new(); // Key is comments parent_id, thus a Vec to allow duplicates
        let file = File::open(&convert_options.comment_jsonl_path)?;
        let reader = BufReader::new(file);

        for line in reader.lines() {
            let line = line?;
            let parsed: RedditComment = serde_json::from_str(&line).unwrap();

            comments
                .entry(
                    parsed
                        .parent_id
                        .split('_')
                        .next_back()
                        .unwrap_or(&parsed.parent_id)
                        .to_owned(),
                )
                .or_default()
                .push(parsed);
        }

        info!("Loading post archive...");

        let mut posts: HashMap<String, RedditPost> = HashMap::new(); // Key is post_id
        let file = File::open(&convert_options.post_jsonl_path)?;
        let reader = BufReader::new(file);

        for (index, line) in reader.lines().enumerate() {
            let line = line?;
            match serde_json::from_str::<RedditPost>(&line) {
                Ok(parsed) => posts.insert(parsed.id.clone(), parsed),
                Err(e) => {
                    panic!("Failed to deserialize on jsonl line {}: {e}", index + 1)
                }
            };
        }

        let post_count = posts.len();

        let pb = ProgressBar::new(post_count as u64);

        info!("Generating {post_count} post archives...");

        for post in posts {
            let orig_post = post.1;
            let mut new_post = RedditPostArchive {
                title: orig_post.title,
                name: orig_post.name,
                url: orig_post.url,
                selftext: orig_post.selftext,
                score: orig_post.score,
                upvote_ratio: orig_post.upvote_ratio,
                permalink: orig_post.permalink,
                id: orig_post.id,
                author: orig_post.author,
                link_flair_text: orig_post.link_flair_text,
                num_comments: orig_post.num_comments,
                over_18: orig_post.over_18,
                spoiler: orig_post.spoiler,
                pinned: orig_post.stickied,
                locked: orig_post.quarantine.unwrap_or(false),
                distinguished: orig_post.distinguished,
                created_utc: orig_post.created_utc as f64,
                comments: Vec::new(),
            };

            let new_post_id = new_post.id.clone();

            if let Some(top_level_comments) = comments.get(&new_post_id) {
                for comment in top_level_comments {
                    new_post
                        .comments
                        .push(build_comment_tree(&comments, comment));
                }
            }
            pb.inc(1);

            let mut output_file_path = convert_options.output_path.clone();

            output_file_path.push(new_post_id);
            output_file_path.set_extension("json");

            if !output_file_path.exists() || convert_options.overwrite_existing {
                let json_data = serde_json::to_string_pretty(&new_post).unwrap();
                let mut file = File::create(output_file_path).unwrap();
                file.write_all(json_data.as_bytes()).unwrap();
            } else {
                info!("Skipping {}", output_file_path.display());
            }
        }
    }

    Ok(())
}

fn build_comment_tree(
    comments: &HashMap<String, Vec<RedditComment>>,
    comment: &RedditComment,
) -> RedditCommentArchive {
    let mut archived = RedditCommentArchive {
        author: comment.author.to_owned(),
        id: comment.id.to_owned(),
        score: comment.score,
        subreddit: comment.subreddit.to_owned(),
        author_flair: comment.author_flair_text.to_owned(),
        submission: comment.link_id.to_owned(), // or new_post_id if passed separately
        stickied: false,
        body: comment.body.to_owned(),
        is_submitter: false,
        distinguished: comment.distinguished.to_owned(),
        created_utc: comment.created_utc as f64,
        parent_id: comment.parent_id.to_owned(),
        replies: Vec::new(),
    };

    if let Some(children) = comments.get(&comment.id) {
        for child in children {
            archived.replies.push(build_comment_tree(comments, child));
        }
    }

    archived
}
