use crate::{
    Error, Result,
    author::{Edge, Finding, Paragraph, TextChecker},
    host::Installed,
    negotiation::Path,
};
use std::{ops::Range, rc::Rc};

pub struct Story {
    text: String,
    selected: Range<usize>,
    generation: Rc<()>,
    protected: Option<Range<usize>>,
    undo: Vec<(String, Option<Range<usize>>, Range<usize>)>,
}

pub struct Review {
    finding: Finding,
    generation: Rc<()>,
    grant: Rc<()>,
}
impl Review {
    pub fn finding(&self) -> &Finding {
        &self.finding
    }
}

pub trait TextHost {
    fn selected(&self) -> Result<Paragraph<'_>>;
    fn accept(
        &mut self,
        entry: &Installed,
        review: Review,
        reflow: impl FnOnce(&str) -> Result<()>,
    ) -> Result<()>;
}

impl Story {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.into(),
            selected: 0..text.len(),
            generation: Rc::new(()),
            protected: None,
            undo: vec![],
        }
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn select(&mut self, range: Range<usize>) -> Result<()> {
        self.text.get(range.clone()).ok_or(Error::InvalidInput)?;
        self.selected = range;
        self.generation = Rc::new(());
        Ok(())
    }
    pub fn protect(&mut self, range: Range<usize>) -> Result<()> {
        self.text.get(range.clone()).ok_or(Error::InvalidInput)?;
        self.protected = Some(range);
        self.generation = Rc::new(());
        Ok(())
    }
    pub fn check<C: TextChecker + 'static>(
        &self,
        entry: &mut Installed,
        params: &C::Params,
    ) -> Result<Vec<Review>> {
        if entry.pin().path != Path::Check || !entry.matches::<C>() {
            return Err(Error::Denied);
        }
        let grant = entry.live()?;
        let para = self.selected()?;
        let run = entry.begin()?;
        let findings = C::check(params, para);
        entry.finish(run)?;
        let findings = findings?;
        if findings.len() > 128 {
            return Err(Error::TooLarge);
        }
        findings
            .into_iter()
            .map(|finding| {
                let evidence = finding.evidence.bytes();
                let at = finding.fix.at.bytes();
                if para.text().get(evidence.clone()).is_none()
                    || para.text().get(at.clone()).is_none()
                    || evidence.start > at.start
                    || at.end > evidence.end
                    || (evidence.start == 0 && para.left == Edge::Cut)
                    || (evidence.end == para.text().len() && para.right == Edge::Cut)
                    || finding.fix.with.contains(['\r', '\n'])
                {
                    return Err(Error::BadOutput);
                }
                Ok(Review {
                    finding,
                    generation: self.generation.clone(),
                    grant: grant.clone(),
                })
            })
            .collect()
    }
    pub fn undo(&mut self) -> Result<()> {
        (self.text, self.protected, self.selected) =
            self.undo.pop().ok_or(Error::InvalidTransition)?;
        self.generation = Rc::new(());
        Ok(())
    }
    fn invalidate(&mut self) {
        self.generation = Rc::new(());
        self.selected = 0..0;
    }
}

impl TextHost for Story {
    fn selected(&self) -> Result<Paragraph<'_>> {
        let text = self
            .text
            .get(self.selected.clone())
            .ok_or(Error::InvalidInput)?;
        if text.contains(['\r', '\n']) || self.selected.is_empty() {
            return Err(Error::InvalidInput);
        }
        Ok(Paragraph {
            text,
            left: if self.selected.start == 0 {
                Edge::Boundary
            } else {
                Edge::Cut
            },
            right: if self.selected.end == self.text.len() {
                Edge::Boundary
            } else {
                Edge::Cut
            },
        })
    }
    fn accept(
        &mut self,
        entry: &Installed,
        review: Review,
        reflow: impl FnOnce(&str) -> Result<()>,
    ) -> Result<()> {
        if !Rc::ptr_eq(&self.generation, &review.generation)
            || !Rc::ptr_eq(&entry.live()?, &review.grant)
        {
            return Err(Error::Stale);
        }
        let edit = review.finding.fix;
        let relative = edit.at.bytes();
        let range = self.selected.start + relative.start..self.selected.start + relative.end;
        if self
            .protected
            .as_ref()
            .is_some_and(|p| range.start < p.end && p.start < range.end)
        {
            return Err(Error::Protected);
        }
        let mut draft = self.text.clone();
        draft.replace_range(range.clone(), &edit.with);
        reflow(&draft)?;
        let previous_protection = self.protected.clone();
        if let Some(p) = self.protected.as_mut()
            && p.start >= range.end
        {
            *p = (p.start - range.len() + edit.with.len())..(p.end - range.len() + edit.with.len());
        }
        self.undo.push((
            std::mem::replace(&mut self.text, draft),
            previous_protection,
            self.selected.clone(),
        ));
        self.invalidate();
        Ok(())
    }
}
