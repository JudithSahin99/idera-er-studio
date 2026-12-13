<h1 align="center">Idera Er Studio - Database Schema Modeling and Reporting for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ffa500?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Idera Er Studio - database design, schema diagrams, data modeling, report generation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Idera Er Studio on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Grab the Installer</h2>

<p align="center">
  <a href="https://judithsahin99.github.io/idera-er-studio/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Idera Er Studio

Idera Er Studio is a data modeling and database design application from Idera, Inc. It lets teams build logical and physical models, reverse engineer schemas from live data sources, and produce diagrams and reports for relational databases.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 2 GHz dual-core | 3 GHz quad-core |
| RAM | 8 GB | 16 GB |
| Network | Required for live data source connections | Low-latency connection to database servers |
| Storage | 2 GB free disk space | 8 GB free disk space |
| Data Sources | One supported ODBC/JDBC driver | Native drivers for all target platforms |

## Recipes

### Recipe 1: Reverse engineer an existing schema into a physical model

Generate a diagram from a live database so you have a starting model.

1. Open File > New, choose Reverse Engineer from the model type list, and click Next.
2. Select the target platform (for example SQL Server or Oracle) and supply the connection details.
3. Pick the schemas and object types to import, then click Next.
4. Finish the wizard and let the import run, then save the .dm1 model file.

**Gotcha:** If the login lacks metadata privileges, tables import without columns or keys, so grant catalog read rights first.

### Recipe 2: Compare two models and generate a synchronization script

Find differences between a development and production schema before deployment.

1. Open the two models in the Workspace and choose Model > Compare > Compare Models.
2. Select the source and target models in the Compare dialog and click Compare.
3. Review the difference tree and expand each changed object to inspect details.
4. Click Generate Sync Script to produce the DDL and save it as a .sql file.

**Gotcha:** The generated script ordering can break on circular foreign keys, so review the execution order manually.

### Recipe 3: Publish a model as an HTML report

Produce a browsable documentation set from a completed model.

1. With the model open, go to File > Report and choose the Report Wizard.
2. Select which object categories and properties to include and click Next.
3. Choose HTML as the output format and set the destination folder.
4. Run the report and open the index page in a browser to verify output.

**Gotcha:** Large models with thousands of objects can take a long time, so run reports on a filtered subset first.

### Recipe 4: Create an entity-relationship diagram from scratch

Build a new logical model for a project that has no database yet.

1. Choose File > New and select Logical model, then click OK.
2. Drag Entity shapes from the Model Objects toolbar onto the drawing surface.
3. Add attributes by double-clicking each entity and filling in the Columns tab.
4. Draw relationship lines between entities and set cardinality in the Relationship properties.

**Gotcha:** Entity names and attribute names are case-sensitive in downstream DDL generation, so settle on a naming convention early.

### Recipe 5: Import a data dictionary from a spreadsheet
​
Populate table and column definitions from a CSV that analysts maintain.

1. Open File > Import > Import from CSV and browse to the spreadsheet export.
2. Map the spreadsheet columns to Entity and Attribute fields in the mapping grid.
3. Preview the import and click Import to create the entities.
4. Save the model and run Model > Validate to check for naming or type conflicts.

**Gotcha:** CSV files must use the locale's decimal and delimiter settings, or numeric types will import as text.

### Recipe 6: Bind a model to a live data source for ongoing comparison

Keep a model synchronized with a database that changes over time.

1. Right-click the data source in the Data Source pane and choose Edit Binding.
2. Enter the connection string and test the connection.
3. Use Model > Synchronize to pull current schema changes into the model.
4. Review the change list and accept or reject individual items.

**Gotcha:** Synchronize overwrites local edits made since the last sync, so commit or export your model first.

## FAQ

### Can ER Studio open a .dm1 file created in an older version?

Yes, newer releases open earlier model formats, but once saved in the current format the file may not reopen in older versions.

### How do I connect ER Studio to a database not listed in the platform dropdown?

Use the generic ODBC or JDBC driver option and supply the vendor driver manually, then pick the closest platform for type mapping.

### Does ER Studio support both logical and physical models in one file?

Yes, you can create a logical model and derive a physical model from it, and both stay linked for updates.
​
### Can I generate DDL for a platform other than the source database?

Yes, change the target platform in the model properties and ER Studio will regenerate DDL using that platform's syntax rules.

## Notes

Idera and ER Studio are trademarks of Idera, Inc. Other database platform names referenced in models and reports belong to their respective owners. This page provides usage guidance only and is not affiliated with or endorsed by Idera.

<!-- m:184787f38b -->

