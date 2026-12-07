use serde::{Deserialize, Serialize};
use anyhow::Result;
use reqwest::Client;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternMatch {
    pub platform: String,
    pub url: String,
    pub username: String,
    pub context: Option<String>,
    pub matched_pattern: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PastebinResult {
    pub url: String,
    pub title: String,
    pub date: String,
    pub matches: Vec<String>,
}

pub struct PatternSearcher {
    client: Client,
}

impl PatternSearcher {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(20))
            .user_agent("Mozilla/5.0 (compatible; EmailOSINT/1.0)")
            .build()
            .unwrap();
        
        Self { client }
    }
    
    /// Extrae el username base del email
    pub fn extract_username(&self, email: &str) -> String {
        email.split('@').next().unwrap_or("").to_string()
    }
    
    /// Busca el patrón del username en múltiples plataformas
    pub async fn search_pattern(&self, email: &str) -> Result<Vec<PatternMatch>> {
        let username = self.extract_username(email);
        let mut matches = Vec::new();
        
        // Búsqueda en GitHub
        if let Some(github_matches) = self.search_github(&username).await {
            matches.extend(github_matches);
        }
        
        // Búsqueda en Reddit
        if let Some(reddit_matches) = self.search_reddit(&username).await {
            matches.extend(reddit_matches);
        }
        
        // Búsqueda en Stack Overflow
        if let Some(so_matches) = self.search_stackoverflow(&username).await {
            matches.extend(so_matches);
        }
        
        // Búsqueda en Twitter/X
        if let Some(twitter_matches) = self.search_twitter(&username).await {
            matches.extend(twitter_matches);
        }
        
        // Búsqueda en Instagram
        if let Some(ig_matches) = self.search_instagram(&username).await {
            matches.extend(ig_matches);
        }
        
        // Búsqueda en TikTok
        if let Some(tt_matches) = self.search_tiktok(&username).await {
            matches.extend(tt_matches);
        }
        
        // Búsqueda en Telegram
        if let Some(tg_matches) = self.search_telegram(&username).await {
            matches.extend(tg_matches);
        }
        
        // Búsqueda en Discord
        if let Some(dc_matches) = self.search_discord(&username).await {
            matches.extend(dc_matches);
        }
        
        Ok(matches)
    }
    
    async fn search_github(&self, username: &str) -> Option<Vec<PatternMatch>> {
        let url = format!("https://api.github.com/users/{}", username);
        
        match self.client.get(&url).send().await {
            Ok(response) if response.status().is_success() => {
                #[derive(Deserialize)]
                struct GitHubUser {
                    login: String,
                    name: Option<String>,
                    bio: Option<String>,
                    location: Option<String>,
                    email: Option<String>,
                    twitter_username: Option<String>,
                    public_repos: i32,
                    followers: i32,
                    following: i32,
                    created_at: String,
                }
                
                if let Ok(user) = response.json::<GitHubUser>().await {
                    let context = format!(
                        "Name: {}, Bio: {}, Location: {}, Email: {}, Created: {}",
                        user.name.unwrap_or_default(),
                        user.bio.unwrap_or_default(),
                        user.location.unwrap_or_default(),
                        user.email.unwrap_or_default(),
                        user.created_at
                    );
                    
                    return Some(vec![PatternMatch {
                        platform: "GitHub".to_string(),
                        url: format!("https://github.com/{}", username),
                        username: user.login,
                        context: Some(context),
                        matched_pattern: username.to_string(),
                    }]);
                }
            }
            _ => {}
        }
        
        None
    }
    
    async fn search_reddit(&self, username: &str) -> Option<Vec<PatternMatch>> {
        let url = format!("https://www.reddit.com/user/{}/about.json", username);
        
        match self.client.get(&url).send().await {
            Ok(response) if response.status().is_success() => {
                #[derive(Deserialize)]
                struct RedditResponse {
                    data: RedditUser,
                }
                
                #[derive(Deserialize)]
                struct RedditUser {
                    name: String,
                    created: f64,
                    link_karma: i64,
                    comment_karma: i64,
                }
                
                if let Ok(data) = response.json::<RedditResponse>().await {
                    let created_date = chrono::DateTime::from_timestamp(data.data.created as i64, 0)
                        .map(|dt| dt.to_rfc3339())
                        .unwrap_or_default();
                    
                    let context = format!(
                        "Karma: {} (link) + {} (comment), Created: {}",
                        data.data.link_karma,
                        data.data.comment_karma,
                        created_date
                    );
                    
                    return Some(vec![PatternMatch {
                        platform: "Reddit".to_string(),
                        url: format!("https://www.reddit.com/user/{}", username),
                        username: data.data.name,
                        context: Some(context),
                        matched_pattern: username.to_string(),
                    }]);
                }
            }
            _ => {}
        }
        
        None
    }
    
    async fn search_stackoverflow(&self, username: &str) -> Option<Vec<PatternMatch>> {
        let url = format!(
            "https://api.stackexchange.com/2.3/users?inname={}&site=stackoverflow",
            username
        );
        
        match self.client.get(&url).send().await {
            Ok(response) if response.status().is_success() => {
                #[derive(Deserialize)]
                struct StackResponse {
                    items: Vec<StackUser>,
                }
                
                #[derive(Deserialize)]
                struct StackUser {
                    display_name: String,
                    user_id: i64,
                    reputation: i64,
                    creation_date: i64,
                }
                
                if let Ok(data) = response.json::<StackResponse>().await {
                    if let Some(user) = data.items.first() {
                        let created_date = chrono::DateTime::from_timestamp(user.creation_date, 0)
                            .map(|dt| dt.to_rfc3339())
                            .unwrap_or_default();
                        
                        let context = format!(
                            "Reputation: {}, Created: {}",
                            user.reputation,
                            created_date
                        );
                        
                        return Some(vec![PatternMatch {
                            platform: "Stack Overflow".to_string(),
                            url: format!("https://stackoverflow.com/users/{}", user.user_id),
                            username: user.display_name.clone(),
                            context: Some(context),
                            matched_pattern: username.to_string(),
                        }]);
                    }
                }
            }
            _ => {}
        }
        
        None
    }
    
    async fn search_twitter(&self, username: &str) -> Option<Vec<PatternMatch>> {
        // Twitter requiere API key, aquí verificamos si existe el perfil
        let url = format!("https://twitter.com/{}", username);
        
        match self.client.head(&url).send().await {
            Ok(response) if response.status().is_success() => {
                Some(vec![PatternMatch {
                    platform: "Twitter/X".to_string(),
                    url: url.clone(),
                    username: username.to_string(),
                    context: Some("Profile exists (requires login for details)".to_string()),
                    matched_pattern: username.to_string(),
                }])
            }
            _ => None,
        }
    }
    
    async fn search_instagram(&self, username: &str) -> Option<Vec<PatternMatch>> {
        let url = format!("https://www.instagram.com/{}/?__a=1", username);
        
        match self.client.get(&url).send().await {
            Ok(response) if response.status().is_success() => {
                Some(vec![PatternMatch {
                    platform: "Instagram".to_string(),
                    url: format!("https://www.instagram.com/{}", username),
                    username: username.to_string(),
                    context: Some("Profile found".to_string()),
                    matched_pattern: username.to_string(),
                }])
            }
            _ => None,
        }
    }
    
    async fn search_tiktok(&self, username: &str) -> Option<Vec<PatternMatch>> {
        let url = format!("https://www.tiktok.com/@{}", username);
        
        match self.client.head(&url).send().await {
            Ok(response) if response.status().is_success() => {
                Some(vec![PatternMatch {
                    platform: "TikTok".to_string(),
                    url: url.clone(),
                    username: username.to_string(),
                    context: Some("Profile exists".to_string()),
                    matched_pattern: username.to_string(),
                }])
            }
            _ => None,
        }
    }
    
    async fn search_telegram(&self, username: &str) -> Option<Vec<PatternMatch>> {
        let url = format!("https://t.me/{}", username);
        
        match self.client.head(&url).send().await {
            Ok(response) if response.status().is_success() => {
                Some(vec![PatternMatch {
                    platform: "Telegram".to_string(),
                    url: url.clone(),
                    username: username.to_string(),
                    context: Some("Profile/channel exists".to_string()),
                    matched_pattern: username.to_string(),
                }])
            }
            _ => None,
        }
    }
    
    async fn search_discord(&self, username: &str) -> Option<Vec<PatternMatch>> {
        // Discord requiere bot token para búsqueda real
        // Aquí solo registramos el username para búsqueda manual
        None
    }
    
    /// Busca en Pastebin y sitios similares
    pub async fn search_pastebins(&self, pattern: &str) -> Result<Vec<PastebinResult>> {
        let mut results = Vec::new();
        
        // Google search para pastebins
        let query = format!("site:pastebin.com OR site:paste.ee OR site:ghostbin.com \"{}\"", pattern);
        
        // Nota: Requiere API de Google Custom Search o scraping
        // Por ahora retornamos vacío, pero la estructura está lista
        
        Ok(results)
    }
}

impl Default for PatternSearcher {
    fn default() -> Self {
        Self::new()
    }
}
