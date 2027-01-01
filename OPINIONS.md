# Opinions
These list items are desired characteristics of the finished product; they should not be taken as immediate requests for implementation, rather a list of ideas added to over time, which will only become relevant to implementation when a feature related to one of these opinions is being implemented.

- Describe links themselves, including broken ones, rather than silently following them.
- Hidden files should be visible by default
- File extensions should be visible by default
- No directory-local sidecar files like ._ or DS_Store like Finder uses - any directory-specific app config should still be stored in a central location
- Renaming a file to an existing filename must alert the user and ask them to confirm overwriting
- Only copy between drives, not copy then delete
- Deletes must not follow links
- A folder cannot be copied into itself
- Don't expose raw OS paths as the universal identifier for a node - this will ensure smoother implementation of remote storage support & plugin-provided filesystems