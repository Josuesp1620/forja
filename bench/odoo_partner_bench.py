# Runs inside `odoo shell` against a fresh database with only `base`.
# Mirrors the contact steps of `crisol bench` so both can be compared.
import os
import time


class OdooPartnerBench:
    page_size = 80

    def __init__(self, environment, records):
        self.environment = environment
        self.records = records

    def measure(self, name, rows, operation):
        cursor = self.environment.cr
        queries_before = cursor.sql_log_count
        started = time.perf_counter()
        result = operation()
        self.environment.flush_all()
        elapsed = (time.perf_counter() - started) * 1000
        queries = cursor.sql_log_count - queries_before
        rate = rows / (elapsed / 1000) if elapsed else 0
        print(f"{name:<44} {rows:>9} rows {elapsed:>10.1f} ms {rate:>12.0f} rows/s {queries:>5} queries", flush=True)
        return result

    def run(self):
        partner_model = self.environment["res.partner"]
        values = [
            {
                "name": f"Contact {index:07}",
                "email": f"contact{index}@example.com",
                "city": "Lima" if index % 3 == 0 else "Arequipa",
            }
            for index in range(self.records)
        ]
        partners = self.measure("create contacts (one call)", self.records, lambda: partner_model.create(values))
        self.environment.cr.commit()
        domain = [("name", "ilike", "contact 00012"), ("city", "=", "Lima")]
        page = self.measure(
            "list view: ilike search + count",
            self.page_size,
            lambda: (partner_model.search(domain, limit=self.page_size), partner_model.search_count(domain))[0],
        )
        self.environment.invalidate_all()
        first_page = partner_model.browse(partners.ids[: self.page_size])
        self.measure("read one page (80 records)", self.page_size, lambda: first_page.read(["name", "email", "city", "active"]))
        tenth = partners[: self.records // 10]
        self.measure("write one field on 10% of contacts", len(tenth), lambda: tenth.write({"city": "Cusco"}))
        self.environment.cr.commit()
        del page


OdooPartnerBench(env, int(os.environ.get("BENCH_RECORDS", "100000"))).run()
