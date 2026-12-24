//! Speech, cloud speech, the model files, the new-version look and the session watch, where the system has no worker
//! or watch yet.

use kx_module_api::ports::{
    AppVersion, CheckAsk, CheckDone, CloudAsk, CloudFault, CloudNote, CloudRun, CloudSpeech,
    CloudTest, Device, Drive, FactsAsk, FetchAsk, FetchNote, FetchRun, Fingerprint, FolderScan,
    JobLimits, ModelError, ModelFacts, ModelFiles, News, NewsAsk, NewsError, SessionError,
    SessionNote, SessionRun, SessionWatch, Speech, SpeechAsk, SpeechError, SpeechNote, SpeechRun,
};
use std::path::Path;

/// No voice worker: every ask finds it gone, and no check clip shipped.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoSpeech;

impl Speech for NoSpeech {
    fn open(
        &self,
        _: SpeechAsk,
        _: Box<dyn Fn(SpeechNote) + Send>,
    ) -> Result<Box<dyn SpeechRun>, SpeechError> {
        Err(SpeechError::Gone)
    }

    fn devices(&self, _: &JobLimits) -> Result<Vec<Device>, SpeechError> {
        Err(SpeechError::Gone)
    }

    fn facts(&self, _: &FactsAsk) -> Result<ModelFacts, SpeechError> {
        Err(SpeechError::Gone)
    }

    fn check(
        &self,
        _: CheckAsk,
        _: Box<dyn Fn(SpeechNote) + Send>,
    ) -> Result<CheckDone, SpeechError> {
        Err(SpeechError::Gone)
    }

    fn clips(&self) -> Vec<String> {
        Vec::new()
    }
}

/// No cloud worker: every send and key test finds it gone.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoCloud;

impl CloudSpeech for NoCloud {
    fn send(
        &self,
        _: CloudAsk,
        _: Box<dyn Fn(CloudNote) + Send>,
    ) -> Result<Box<dyn CloudRun>, CloudFault> {
        Err(CloudFault::Gone)
    }

    fn test(&self, _: CloudTest) -> Result<(), CloudFault> {
        Err(CloudFault::Gone)
    }
}

/// No drive is listed and no file is read, written or downloaded.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoModels;

impl ModelFiles for NoModels {
    fn drives(&self) -> Vec<Drive> {
        Vec::new()
    }

    fn make(&self, _: &Path) -> Result<(), ModelError> {
        Err(ModelError::Io)
    }

    fn scan(&self, _: &Path, _: &[String]) -> Result<FolderScan, ModelError> {
        Err(ModelError::Io)
    }

    fn fingerprint(&self, _: &Path) -> Result<Fingerprint, ModelError> {
        Err(ModelError::Io)
    }

    fn fetch(
        &self,
        _: FetchAsk,
        _: Box<dyn Fn(FetchNote) + Send>,
    ) -> Result<Box<dyn FetchRun>, ModelError> {
        Err(ModelError::Gone)
    }

    fn remove(&self, _: &Path) -> Result<(), ModelError> {
        Err(ModelError::Io)
    }
}

/// No news worker: every look finds it gone.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoNews;

impl News for NoNews {
    fn look(&self, _: &NewsAsk) -> Result<AppVersion, NewsError> {
        Err(NewsError::Gone)
    }
}

/// No session change can be heard.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoSession;

impl SessionWatch for NoSession {
    fn watch(
        &self,
        _: Box<dyn Fn(SessionNote) + Send>,
    ) -> Result<Box<dyn SessionRun>, SessionError> {
        Err(SessionError::Unavailable)
    }
}
