//! One assistant request from start to finish, shared by both editions: the platform creates
//! a [`Job`], decodes the sources it asks for (at the project rate) and hands them over, then
//! runs it. The web worker drives it through `worker-wasm`, the desktop backend directly; the
//! UI only sees the JSON of [`JobRequest`] and [`JobResult`].

use project::{Project, Source};
use render::{ProjectRender, RenderOptions, project_end};
use serde::{Deserialize, Serialize};

use crate::analysis::{self, Analysis};
use crate::master;
use crate::suggestion::Suggestion;
use crate::template::Template;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "AiRequest"))]
pub enum JobRequest {
    /// Measures the project as it plays (master inserts included), or one range of it in
    /// project frames.
    Analyze { range: Option<(u64, u64)> },
    /// Suggests a master chain from the template's master section.
    Master { template: Box<Template> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "AiResult"))]
pub enum JobResult {
    Analysis {
        analysis: Analysis,
    },
    Master {
        suggestion: Suggestion,
        before: Analysis,
        after: Analysis,
    },
}

pub struct Job {
    request: JobRequest,
    project: Project,
    render: ProjectRender,
}

impl Job {
    pub fn new(project: Project, request: JobRequest) -> Result<Job, String> {
        let (rendered, options) = match &request {
            JobRequest::Analyze { range } => {
                let mut options = RenderOptions::whole(&project);
                if let Some((start, end)) = *range {
                    if end <= start {
                        return Err("empty range".into());
                    }
                    options.range = start..end;
                }
                (project.clone(), options)
            }
            JobRequest::Master { template } => {
                if template.master.is_none() {
                    return Err(format!(
                        "template \"{}\" has no master section",
                        template.name
                    ));
                }
                let prepared = master::prepare(&project);
                let options = RenderOptions {
                    range: 0..project_end(&prepared),
                    solo: None,
                    master_inserts: false,
                };
                (prepared, options)
            }
        };
        Ok(Job {
            request,
            project,
            render: ProjectRender::new(rendered, options),
        })
    }

    /// Sources to decode (at the project rate) and pass to [`Job::add_source`].
    pub fn missing_sources(&self) -> Vec<Source> {
        self.render.missing_sources().into_iter().cloned().collect()
    }

    pub fn add_source(&mut self, id: u32, channels: Vec<Vec<f32>>) -> Result<(), String> {
        self.render
            .add_source(id, channels)
            .map_err(|e| e.to_string())
    }

    pub fn run(self) -> Result<JobResult, String> {
        let rate = f64::from(self.project.sample_rate);
        let mix = self.render.render().map_err(|e| e.to_string())?;
        Ok(match self.request {
            JobRequest::Analyze { .. } => JobResult::Analysis {
                analysis: analysis::analyze(&mix.left, &mix.right, rate),
            },
            JobRequest::Master { template } => {
                let target = template.master.expect("checked in new");
                let r = master::suggest(&self.project, &mix.left, &mix.right, rate, &target);
                JobResult::Master {
                    suggestion: r.suggestion,
                    before: r.before,
                    after: r.after,
                }
            }
        })
    }
}
