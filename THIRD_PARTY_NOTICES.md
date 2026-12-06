# Third-party notices

Crisol's localization data in `modules/base` and `modules/l10n_pe` (countries,
states, country groups, currencies, languages and their Spanish names,
timezones) is
derived from the sources below. Facts not covered by them (tax ID labels,
members of the Andean Community, Pacific Alliance and Mercosur, currency
subunit names, INEI ubigeo department codes) are public information compiled
by the Crisol authors.

| Source | Version | License | Used for |
|---|---|---|---|
| [Unicode CLDR](https://cldr.unicode.org/) JSON (`cldr-core`, `cldr-localenames-full`, `cldr-numbers-full`, `cldr-dates-full`) | 49.0.0 | Unicode License v3 | Country, language and currency names; ISO codes; currency decimals, symbols and symbol position; current currency of each country; subdivision codes; EU and South America members; date, time and number formats; first day of the week; writing direction |
| Unicode CLDR subdivision names (`common/subdivisions/en.xml`, `es.xml`) | release 49 | Unicode License v3 | State names (English and Spanish) |
| [Google libphonenumber](https://github.com/google/libphonenumber) metadata, as packaged by [libphonenumber-js](https://gitlab.com/catamphetamine/libphonenumber-js) | libphonenumber-js 1.13.18 | Apache-2.0 (data), MIT (package) | Country calling codes |
| [IANA Time Zone Database](https://www.iana.org/time-zones) | 2026e | Public domain | Timezone names (`modules/base/data/timezones.txt`) |
| [Google libaddressinput](https://github.com/google/libaddressinput) `countryinfo.txt` | commit 81eb9628382b07d371d8ea0b11badf7de3857fd5 | Apache-2.0 | Address layouts, required zip code and state |

## Unicode CLDR

Copyright © 2001–2026 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.

## Google libphonenumber

Copyright (C) 2009 The Libphonenumber Authors.

Licensed under the Apache License, Version 2.0 (the "License"); you may not
use these files except in compliance with the License. You may obtain a copy
of the License at <http://www.apache.org/licenses/LICENSE-2.0>. Unless
required by applicable law or agreed to in writing, software distributed under
the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
CONDITIONS OF ANY KIND, either express or implied. See the License for the
specific language governing permissions and limitations under the License.

The country calling codes were read from the metadata distributed by
libphonenumber-js:

    (The MIT License)
    
    Copyright (c) 2016 @catamphetamine <purecatamphetamine@gmail.com>
    
    Permission is hereby granted, free of charge, to any person obtaining
    a copy of this software and associated documentation files (the
    'Software'), to deal in the Software without restriction, including
    without limitation the rights to use, copy, modify, merge, publish,
    distribute, sublicense, and/or sell copies of the Software, and to
    permit persons to whom the Software is furnished to do so, subject to
    the following conditions:
    
    The above copyright notice and this permission notice shall be
    included in all copies or substantial portions of the Software.
    
    THE SOFTWARE IS PROVIDED 'AS IS', WITHOUT WARRANTY OF ANY KIND,
    EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
    MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
    IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
    CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
    TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
    SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
## Google libaddressinput

Copyright (C) Google Inc.

Licensed under the Apache License, Version 2.0 (the "License"); you may not
use these files except in compliance with the License. You may obtain a copy
of the License at <http://www.apache.org/licenses/LICENSE-2.0>. Unless
required by applicable law or agreed to in writing, software distributed under
the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
CONDITIONS OF ANY KIND, either express or implied. See the License for the
specific language governing permissions and limitations under the License.

The address layouts were converted to Crisol's `%(field)s` address format.
