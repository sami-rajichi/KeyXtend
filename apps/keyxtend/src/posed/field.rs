//! The box in front as the pose has it, in place of the one of the system: nothing that the person at the PC does in
//! another program reaches the suggestions of the build that is filmed.

use super::pose::{Pose, Poses};
use kx_module_api::Redacted;
use kx_module_api::ports::{
    FieldChange, FieldConfig, FieldEnds, FieldError, FieldKind, FieldRead, FieldRun, FieldWatch,
    last_words,
};
use std::sync::Arc;

/// Watches the posed box.
pub struct PosedBox(pub Arc<Poses>);

/// A watch of it.
struct Run(Arc<Poses>);

/// The box of `pose`: each is a new one, unless it only types or clicks in the last.
fn change(pose: &Pose) -> FieldChange {
    let kind = if pose.secret {
        FieldKind::Password
    } else {
        FieldKind::Text
    };
    FieldChange {
        kind,
        box_id: pose.boxed,
    }
}

impl FieldWatch for PosedBox {
    fn watch(
        &self,
        _: FieldConfig,
        tell: Box<dyn Fn(FieldChange) + Send>,
    ) -> Result<Box<dyn FieldRun>, FieldError> {
        tell(change(&self.0.now()));
        let new = |pose: &Pose| pose.boxed == pose.number;
        self.0.hear(Box::new(move |pose| {
            if new(pose) {
                tell(change(pose));
            }
        }));
        Ok(Box::new(Run(Arc::clone(&self.0))))
    }
}

impl FieldRun for Run {
    fn kind(&self) -> FieldKind {
        change(&self.0.now()).kind
    }

    fn before_cursor(&mut self, max_words: u8) -> Result<FieldRead, FieldError> {
        let pose = self.0.now();
        let kind = change(&pose).kind;
        let words = || last_words(&pose.before, max_words).to_owned();
        Ok(FieldRead {
            kind,
            text: kind.reads().then(|| Redacted::new(words())),
        })
    }

    fn ends_with(&mut self, text: &Redacted<String>) -> FieldEnds {
        let pose = self.0.now();
        let kind = change(&pose).kind;
        let ends = kind.reads() && pose.before.ends_with(text.expose());
        FieldEnds::new(kind, Some(ends))
    }

    fn look(&mut self) -> Result<Option<FieldChange>, FieldError> {
        Ok(Some(change(&self.0.now())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::posed::pose::tests::told;
    use kx_test_support::tempdir::TempDir;
    use std::sync::Mutex;

    const CONFIG: FieldConfig = FieldConfig {
        read_ms: 1,
        read_chars: 9,
    };

    #[test]
    fn each_pose_is_a_new_box_with_its_own_text() {
        let dir = TempDir::new("posed-box").expect("a folder");
        let file = told(dir.path(), "number = 1\nbefore = \"one of the gar\"");
        let poses = Poses::open(file);
        let heard = Arc::new(Mutex::new(Vec::new()));
        let into = Arc::clone(&heard);
        let tell = Box::new(move |c: FieldChange| into.lock().unwrap().push((c.kind, c.box_id)));
        let watch = PosedBox(Arc::clone(&poses));
        let mut run = watch.watch(CONFIG, tell).expect("a watch");
        let read = run.before_cursor(2).expect("a read");
        assert_eq!(read.kind, FieldKind::Text);
        assert_eq!(read.text, Some(Redacted::new("the gar".into())));
        let ends = |run: &mut dyn FieldRun, text: &str| run.ends_with(&Redacted::new(text.into()));
        assert_eq!(ends(&mut *run, "gar").ends, Some(true));
        assert_eq!(ends(&mut *run, "other").ends, Some(false));
        told(dir.path(), "number = 2\nsecret = true\nbefore = \"none\"");
        poses.look();
        assert_eq!(run.kind(), FieldKind::Password);
        let read = run.before_cursor(2).expect("a read");
        assert_eq!((read.kind, read.text), (FieldKind::Password, None));
        assert_eq!(run.look().expect("a look").map(|c| c.box_id), Some(2));
        told(
            dir.path(),
            "number = 3\ntyped = [\"box\", \"@\"]\nbefore = \"@\"",
        );
        poses.look();
        assert_eq!(run.look().expect("a look").map(|c| c.box_id), Some(2));
        let all = [(FieldKind::Text, 1), (FieldKind::Password, 2)];
        assert_eq!(*heard.lock().unwrap(), all);
    }
}
