//! Pagination of list endpoints.

use crate::http::Request;

/// The number of results Picqer returns in one page.
pub const PAGE_SIZE: usize = 100;

/// A page of a list endpoint, counted from zero.
///
/// Picqer pages by `offset`, with at most [`PAGE_SIZE`] results per page. Some endpoints, such as
/// the one for products, round an offset down to a multiple of that and others skip exactly that
/// many results, so only whole pages can be asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Page(u32);

impl Page {
    /// The first page.
    pub const FIRST: Self = Self(0);

    /// The page with the given index, where zero is the first page.
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    /// The index of the page.
    pub const fn index(self) -> u32 {
        self.0
    }

    /// The offset of the first result of the page.
    pub const fn offset(self) -> u64 {
        self.0 as u64 * PAGE_SIZE as u64
    }

    pub(crate) fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }

    pub(crate) fn apply(self, request: Request) -> Request {
        match self.offset() {
            0 => request,
            offset => request.query("offset", offset.to_string()),
        }
    }
}

macro_rules! collect_pages {
    ($page:ident => $fetch:expr) => {{
        let mut all = ::std::vec::Vec::new();
        let mut previous = ::std::option::Option::None;
        let mut $page = $crate::pagination::Page::FIRST;
        loop {
            let items = $fetch?;
            if items.len() < $crate::pagination::PAGE_SIZE {
                all.extend(items);
                break;
            }
            if previous.as_ref() == ::std::option::Option::Some(&items) {
                return ::std::result::Result::Err($crate::error::Error::UnexpectedResponse(
                    "the API sent the same page twice, so it does not follow the offset",
                ));
            }
            previous = ::std::option::Option::Some(items.clone());
            all.extend(items);
            $page = $page.next();
        }
        Ok(all)
    }};
}

pub(crate) use collect_pages;

macro_rules! collect_before_id {
    ($query:ident, $field:ident => $fetch:expr) => {{
        let mut $query = ::std::clone::Clone::clone($query);
        let mut all = ::std::vec::Vec::new();
        let mut previous = ::std::option::Option::None;
        loop {
            let items = $fetch?;
            let full = items.len() >= $crate::pagination::PAGE_SIZE;
            let lowest = items.iter().map(|item| item.$field).min();
            all.extend(items);
            match lowest {
                ::std::option::Option::Some(lowest) if full => {
                    if previous.is_some_and(|previous| lowest >= previous) {
                        return ::std::result::Result::Err(
                            $crate::error::Error::UnexpectedResponse(
                                "the API sent a page that does not follow beforeid",
                            ),
                        );
                    }
                    previous = ::std::option::Option::Some(lowest);
                    $query = $query.before_id(lowest);
                }
                _ => break,
            }
        }
        Ok(all)
    }};
}

pub(crate) use collect_before_id;

#[cfg(test)]
mod tests {
    use reqwest::Method;

    use super::*;

    #[test]
    fn pages_are_whole_multiples_of_the_page_size() {
        assert_eq!(Page::FIRST.offset(), 0);
        assert_eq!(Page::new(1).offset(), 100);
        assert_eq!(Page::new(u32::MAX).offset(), 429_496_729_500);
    }

    #[test]
    fn the_first_page_sends_no_offset() {
        let request = Request::new(Method::GET, vec!["products".into()]);
        assert!(Page::FIRST.apply(request.clone()).query.is_empty());
        assert_eq!(
            Page::new(2).apply(request).query,
            vec![("offset", "200".to_owned())]
        );
    }
}
