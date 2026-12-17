use super::super::github::Paging;
use super::{Complete, Connection, Fault, Projection, Request};
use concord_core::Coordinate;
use std::collections::{BTreeMap, BTreeSet};

impl Projection {
    pub(in crate::dispatch::forge) async fn complete(
        &self,
        coordinate: &Coordinate,
        connections: BTreeSet<Connection>,
    ) -> std::result::Result<Complete, Fault> {
        self.read(coordinate, connections, false).await
    }

    pub(in crate::dispatch::forge) async fn handoff(
        &self,
        coordinate: &Coordinate,
    ) -> std::result::Result<Complete, Fault> {
        use Connection::*;
        self.read(
            coordinate,
            BTreeSet::from([Children, Blockers, Blocking, Pulls, Comments]),
            true,
        )
        .await
    }

    async fn read(
        &self,
        coordinate: &Coordinate,
        connections: BTreeSet<Connection>,
        strict: bool,
    ) -> std::result::Result<Complete, Fault> {
        let mut coverage = Coverage::default();
        let mut request = Request::first(self.size);
        let mut result = Builder::default();
        let mut active = connections;
        for page in 0..usize::from(self.pages) {
            let raw = self.query(coordinate, &request).await?;
            if strict {
                coverage.check(&raw, &active)?;
            }
            if result.issue.is_none() {
                result.updated.clone_from(&raw.updated);
                result.header(coordinate, &raw)?;
            }
            if active.contains(&Connection::Children) {
                super::super::shape::issues(&mut result.children, &raw.children.nodes)?;
                settle(
                    Connection::Children,
                    &raw.children.info,
                    &mut request.children,
                    &mut active,
                )?;
            }
            if active.contains(&Connection::Blockers) {
                super::super::shape::issues(&mut result.blockers, &raw.blockers.nodes)?;
                settle(
                    Connection::Blockers,
                    &raw.blockers.info,
                    &mut request.blockers,
                    &mut active,
                )?;
            }
            if active.contains(&Connection::Blocking) {
                super::super::shape::issues(&mut result.blocking, &raw.blocking.nodes)?;
                settle(
                    Connection::Blocking,
                    &raw.blocking.info,
                    &mut request.blocking,
                    &mut active,
                )?;
            }
            if active.contains(&Connection::Pulls) {
                super::super::shape::collect(&mut result.pulls, &raw.timeline.nodes)?;
                settle(
                    Connection::Pulls,
                    &raw.timeline.info,
                    &mut request.pulls,
                    &mut active,
                )?;
            }
            if active.contains(&Connection::Comments) {
                result.append(&raw.comments.nodes, strict)?;
                settle(
                    Connection::Comments,
                    &raw.comments.info,
                    &mut request.comments,
                    &mut active,
                )?;
            }
            if active.is_empty() {
                if strict {
                    result.validate(&raw)?;
                }
                return Ok(result.finish(page + 1));
            }
            if page + 1 == usize::from(self.pages) {
                break;
            }
        }
        Err(super::super::github::provider(
            "page-limit",
            format!(
                "GitHub Issue projection exceeds the {} page limit",
                self.pages
            ),
        ))
    }
}

#[derive(Default)]
struct Builder {
    issue: Option<super::Issue>,
    kind: String,
    body: String,
    parent: Option<super::Issue>,
    children: BTreeMap<String, super::Issue>,
    blockers: BTreeMap<String, super::Issue>,
    blocking: BTreeMap<String, super::Issue>,
    pulls: BTreeMap<String, super::Pull>,
    updated: String,
    seen: BTreeSet<String>,
    comments: Vec<super::super::github::Comment>,
}

impl Builder {
    fn append(
        &mut self,
        comments: &[super::super::github::Comment],
        strict: bool,
    ) -> std::result::Result<(), Fault> {
        for comment in comments {
            if self.seen.insert(comment.url.clone()) {
                self.comments.push(comment.clone());
            } else if strict {
                return Err(conflict());
            }
        }
        Ok(())
    }

    fn validate(&self, raw: &super::super::github::Snapshot) -> std::result::Result<(), Fault> {
        if self.children.len() != raw.children.total
            || self.blockers.len() != raw.blockers.total
            || self.blocking.len() != raw.blocking.total
        {
            return Err(conflict());
        }
        if self
            .pulls
            .values()
            .any(|pull| (pull.state == "merged") != pull.merged.is_some())
        {
            return Err(conflict());
        }
        Ok(())
    }

    fn header(
        &mut self,
        coordinate: &Coordinate,
        raw: &super::super::github::Snapshot,
    ) -> std::result::Result<(), Fault> {
        self.issue = Some(super::super::shape::root(coordinate, raw)?);
        self.kind = raw
            .kind
            .as_ref()
            .map(|kind| kind.name.trim())
            .filter(|kind| !kind.is_empty())
            .ok_or_else(|| {
                super::super::github::provider("type", "GitHub Issue has no enabled native type")
            })?
            .to_string();
        self.body.clone_from(&raw.body);
        self.parent = raw
            .parent
            .as_ref()
            .map(super::super::shape::issue)
            .transpose()?;
        Ok(())
    }

    fn finish(self, pages: usize) -> Complete {
        Complete {
            pages,
            updated: self.updated,
            issue: self.issue.expect("first provider page sets Issue"),
            kind: self.kind,
            body: self.body,
            parent: self.parent,
            children: self.children.into_values().collect(),
            blockers: self.blockers.into_values().collect(),
            blocking: self.blocking.into_values().collect(),
            pulls: self.pulls.into_values().collect(),
            comments: self.comments,
        }
    }
}

fn settle(
    connection: Connection,
    page: &Paging,
    cursor: &mut Option<String>,
    active: &mut BTreeSet<Connection>,
) -> std::result::Result<(), Fault> {
    if !page.more {
        active.remove(&connection);
        return Ok(());
    }
    let end = page
        .cursor
        .as_ref()
        .filter(|cursor| !cursor.is_empty())
        .ok_or_else(|| {
            super::super::github::provider(
                "cursor",
                format!(
                    "GitHub {} page has no continuation cursor",
                    name(connection)
                ),
            )
        })?;
    if cursor.as_ref() == Some(end) {
        return Err(super::super::github::provider(
            "cursor",
            format!(
                "GitHub {} continuation cursor did not advance",
                name(connection)
            ),
        ));
    }
    *cursor = Some(end.clone());
    Ok(())
}

fn name(connection: Connection) -> &'static str {
    match connection {
        Connection::Children => "sub-issues",
        Connection::Blockers => "blocked-by",
        Connection::Blocking => "blocking",
        Connection::Pulls => "pulls",
        Connection::Comments => "comments",
    }
}

#[derive(Default)]
struct Coverage {
    revision: Option<(String, String)>,
    counts: BTreeMap<Connection, (usize, usize)>,
}

fn conflict() -> Fault {
    super::super::github::provider(
        "conflict",
        "Inconsistent Issue pages or incomplete history. Refresh issue brief and issue comments before relying on this handoff",
    )
}

impl Coverage {
    fn check(
        &mut self,
        raw: &super::super::github::Snapshot,
        active: &BTreeSet<Connection>,
    ) -> std::result::Result<(), Fault> {
        use Connection::*;
        let revision = (raw.id.clone(), raw.updated.clone());
        if self.revision.get_or_insert_with(|| revision.clone()) != &revision {
            return Err(conflict());
        }
        self.page(active, Children, &raw.children)?;
        self.page(active, Blockers, &raw.blockers)?;
        self.page(active, Blocking, &raw.blocking)?;
        self.page(active, Pulls, &raw.timeline)?;
        self.page(active, Comments, &raw.comments)
    }

    fn page<T>(
        &mut self,
        active: &BTreeSet<Connection>,
        kind: Connection,
        part: &super::super::github::Connection<T>,
    ) -> std::result::Result<(), Fault> {
        let (total, seen) = self.counts.entry(kind).or_insert((part.total, 0));
        if *total != part.total {
            return Err(conflict());
        }
        if active.contains(&kind) {
            *seen += part.nodes.len();
            if *seen > *total || part.info.more != (*seen < *total) {
                return Err(conflict());
            }
        }
        Ok(())
    }
}
