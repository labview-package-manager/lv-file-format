//! Typed, lazy consumer queries for immutable VI resources.

use crate::{DiagramGraph, Error, Lvsr, Result, Rsrc, Version};

/// An immutable VI query view with its save record and version resolved once.
pub struct Vi<'r, 'a> {
    rsrc: &'r Rsrc<'a>,
    save_record: Lvsr,
    version: Version,
}

impl<'r, 'a> Vi<'r, 'a> {
    /// Validates the resource kind and resolves the save record and version once.
    pub(crate) fn new(rsrc: &'r Rsrc<'a>) -> Result<Self> {
        if !rsrc.is_vi() {
            return Err(Error::unsupported("VI query view requires a VI resource"));
        }
        let save_record = rsrc.lvsr()?;
        let version = save_record.version()?;
        Ok(Self {
            rsrc,
            save_record,
            version,
        })
    }

    /// Returns the VI's metadata query group.
    pub fn metadata(&self) -> ViMetadata<'r, 'a> {
        ViMetadata {
            rsrc: self.rsrc,
            save_record: self.save_record,
            version: self.version,
        }
    }

    /// Returns the VI's connector-pane query group.
    pub fn connector_pane(&self) -> ViConnectorPane<'r, 'a> {
        ViConnectorPane {
            rsrc: self.rsrc,
            save_record: self.save_record,
        }
    }

    /// Returns the VI's block-diagram query group.
    pub fn diagram(&self) -> ViDiagram<'r, 'a> {
        ViDiagram { rsrc: self.rsrc }
    }
}

/// Metadata queries for a VI.
pub struct ViMetadata<'r, 'a> {
    rsrc: &'r Rsrc<'a>,
    save_record: Lvsr,
    version: Version,
}

impl<'r, 'a> ViMetadata<'r, 'a> {
    /// Returns the saved LabVIEW version resolved when the VI view was created.
    pub fn version(&self) -> Version {
        self.version
    }

    /// Returns the decoded VI save-record fields resolved when the view was created.
    pub fn save_record(&self) -> Lvsr {
        self.save_record
    }

    /// Reads the optional VI description using the cached LabVIEW version.
    ///
    /// # Errors
    ///
    /// Propagates malformed section or description errors.
    pub fn description(&self) -> Result<Option<&'a [u8]>> {
        self.rsrc.description_with_version(self.version)
    }
}

/// Connector-pane queries for a VI.
pub struct ViConnectorPane<'r, 'a> {
    rsrc: &'r Rsrc<'a>,
    save_record: Lvsr,
}

impl ViConnectorPane<'_, '_> {
    /// Resolves the connector-pane pattern index (0..36).
    ///
    /// Returns `Ok(None)` when the VI is global or polymorphic and therefore
    /// has no connector pane. Missing or malformed data for other VI kinds
    /// remains an error.
    ///
    /// # Errors
    ///
    /// Propagates malformed data, limits, and unsupported descriptor layouts.
    pub fn pattern(&self) -> Result<Option<u8>> {
        if self.save_record.is_global() || self.save_record.is_polymorphic() {
            return Ok(None);
        }
        self.rsrc.connector_pane_pattern()
    }
}

/// Block-diagram queries for a VI.
pub struct ViDiagram<'r, 'a> {
    rsrc: &'r Rsrc<'a>,
}

impl ViDiagram<'_, '_> {
    /// Parses the optional structural block-diagram graph.
    ///
    /// # Errors
    ///
    /// Propagates malformed heap data, limits, and unsupported heap layouts.
    pub fn graph(&self) -> Result<Option<DiagramGraph>> {
        self.rsrc.diagram_graph()
    }
}
